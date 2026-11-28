<script setup lang="ts">
import { computed, ref, watch } from 'vue'
import { apiRequest, apiUpload } from '../services/api'
import ClassLessonDialog from './ClassLessonDialog.vue'

interface Lesson {
  public_id: string
  title: string
  lesson_type: string
  description: string | null
  topic: string | null
  status: string
  teaching_date?: string | null
  teacher_name?: string | null
  has_video?: boolean
  attachment_count?: number
  can_edit?: boolean
  published_at?: string
}

interface Resource {
  public_id: string
  title: string
  description: string | null
  topic: string | null
  file_name: string
  mime_type: string
  file_size_bytes: number
  file_public_id: string | null
  has_file?: boolean
  can_edit?: boolean
  published_at?: string
}

export interface Materials {
  lessons: Lesson[]
  resources: Resource[]
}

function entries(materials: Materials, mode: 'lessons' | 'resources') {
  const lessons = materials.lessons.filter(lesson => (lesson.lesson_type === 'DOCUMENT') === (mode === 'resources'))
    .map(lesson => ({ ...lesson, kind: 'lessons' as const }))
  return mode === 'lessons' ? lessons : [
    ...materials.resources.map(resource => ({ ...resource, kind: 'resources' as const })),
    ...lessons,
  ]
}

const props = defineProps<{ endpoint: string; mode: 'lessons' | 'resources'; staff: boolean; visible: boolean }>()
const emit = defineEmits<{ counts: [lessons: number, resources: number] }>()
const materials = ref<Materials>({ lessons: [], resources: [] })
const library = ref<Materials>({ lessons: [], resources: [] })
const published = computed(() => entries(materials.value, props.mode))
const choices = computed(() => entries(library.value, props.mode).filter(item =>
  !published.value.some(current => key(current) === key(item)) &&
  item.title.toLocaleLowerCase('vi').includes(search.value.trim().toLocaleLowerCase('vi')),
))
const loading = ref(true)
const saving = ref(false)
const libraryLoading = ref(false)
const error = ref('')
const dialogError = ref('')
const status = ref('')
const search = ref('')
const selected = ref<string[]>([])
const picker = ref<HTMLDialogElement>()
const confirmation = ref<HTMLDialogElement>()
const resourceEditor = ref<HTMLDialogElement>()
const editingResource = ref<Resource>()
const resourceDraft = ref({ title: '', topic: '', description: '' })
const lessonDialog = ref<InstanceType<typeof ClassLessonDialog>>()
const uploadDialog = ref<HTMLDialogElement>()
const filePicker = ref<HTMLInputElement>()
const uploads = ref<{ file: File; fileId?: string; resourceId?: string }[]>([])
const uploadForm = ref({ title: '', description: '', topic: '' })
const uploadedCount = ref(0)
const removing = ref<ReturnType<typeof entries>[number]>()
const deletingLesson = ref<Lesson>()
const deleteLessonDialog = ref<HTMLDialogElement>()
const previewTypes = new Set([
  'application/pdf', 'image/jpeg', 'image/png', 'image/gif', 'image/webp',
  'audio/mpeg', 'audio/wav', 'audio/mp4', 'audio/ogg', 'audio/webm', 'audio/aac', 'audio/x-m4a',
  'video/mp4', 'video/webm', 'video/quicktime', 'text/plain',
])

function extBadge(fileName: string) {
  const ext = fileName.match(/\.([a-z\d]+)$/i)?.[1]?.toUpperCase() ?? 'FILE'
  if (ext === 'PDF') return { label: 'PDF', cls: 'bg-rose-100 text-rose-700' }
  if (['DOC', 'DOCX'].includes(ext)) return { label: 'DOC', cls: 'bg-blue-100 text-blue-700' }
  if (['XLS', 'XLSX', 'CSV'].includes(ext)) return { label: 'XLS', cls: 'bg-emerald-100 text-emerald-700' }
  if (['PPT', 'PPTX'].includes(ext)) return { label: 'PPT', cls: 'bg-amber-100 text-amber-800' }
  if (['JPG', 'JPEG', 'PNG', 'WEBP', 'GIF'].includes(ext)) return { label: 'IMG', cls: 'bg-teal-100 text-teal-700' }
  if (['MP4', 'WEBM', 'MOV', 'M4V'].includes(ext)) return { label: 'VID', cls: 'bg-violet-100 text-violet-700' }
  if (['MP3', 'WAV', 'OGG', 'M4A', 'AAC'].includes(ext)) return { label: 'AUD', cls: 'bg-fuchsia-100 text-fuchsia-700' }
  return { label: ext.slice(0, 4), cls: 'bg-slate-100 text-slate-700' }
}

function askDeleteLesson(item: Lesson) {
  deletingLesson.value = item
  dialogError.value = ''
  deleteLessonDialog.value?.showModal()
}

async function confirmDeleteLesson() {
  if (saving.value || !deletingLesson.value) return
  saving.value = true
  status.value = ''
  dialogError.value = ''
  try {
    await apiRequest(`${props.endpoint}/lessons/${encodeURIComponent(deletingLesson.value.public_id)}`, { method: 'DELETE' })
    deleteLessonDialog.value?.close()
    status.value = 'Đã xóa bài giảng vĩnh viễn.'
    await load()
  } catch (cause) {
    dialogError.value = cause instanceof Error ? cause.message : 'Không thể xóa bài giảng.'
  } finally {
    saving.value = false
  }
}
const dateFormat = new Intl.DateTimeFormat('vi-VN', { dateStyle: 'short' })
const sizeFormat = new Intl.NumberFormat('vi-VN', { maximumFractionDigits: 1 })

function mediaDetails(item: Resource) {
  const kind = item.file_name.match(/\.([a-z\d]+)$/i)?.[1]?.toUpperCase() || item.mime_type
  const bytes = item.file_size_bytes
  const size = bytes >= 1048576 ? `${sizeFormat.format(bytes / 1048576)} MiB`
    : bytes >= 1024 ? `${sizeFormat.format(bytes / 1024)} KiB` : `${bytes} B`
  const date = item.published_at ? dateFormat.format(new Date(item.published_at)) : ''
  return [kind, item.has_file ? size : '', item.topic, date].filter(Boolean).join(' · ')
}

function editResource(item: Resource) {
  editingResource.value = item
  resourceDraft.value = { title: item.title, topic: item.topic ?? '', description: item.description ?? '' }
  dialogError.value = ''
  status.value = ''
  resourceEditor.value?.showModal()
}

async function saveResource() {
  if (saving.value || !editingResource.value) return
  saving.value = true
  dialogError.value = ''
  try {
    await apiRequest(`${props.endpoint}/resources/${encodeURIComponent(editingResource.value.public_id)}`, {
      method: 'PATCH',
      body: JSON.stringify(resourceDraft.value),
    })
    resourceEditor.value?.close()
    await load()
    status.value = 'Đã cập nhật tài liệu.'
  } catch (cause) {
    dialogError.value = cause instanceof Error ? cause.message : 'Không thể cập nhật tài liệu.'
  } finally {
    saving.value = false
  }
}

function key(entry: { kind: string; public_id: string }) {
  return `${entry.kind}/${entry.public_id}`
}

async function load() {
  loading.value = true
  error.value = ''
  try {
    materials.value = await apiRequest<Materials>(`${props.endpoint}/materials`)
    emit('counts', entries(materials.value, 'lessons').length, entries(materials.value, 'resources').length)
  } catch (cause) {
    error.value = cause instanceof Error ? cause.message : 'Không thể tải học liệu của lớp.'
  } finally {
    loading.value = false
  }
}

watch(() => props.endpoint, load, { immediate: true })
watch(() => props.visible, visible => {
  if (!visible) {
    picker.value?.close()
    confirmation.value?.close()
  }
})

async function openPicker() {
  selected.value = []
  search.value = ''
  dialogError.value = ''
  libraryLoading.value = true
  picker.value?.showModal()
  try {
    const [lessons, resources] = await Promise.all([
      apiRequest<Lesson[]>('/api/v1/lessons'),
      props.mode === 'resources' ? apiRequest<Resource[]>('/api/v1/resources') : Promise.resolve([]),
    ])
    library.value = { lessons, resources }
  } catch (cause) {
    dialogError.value = cause instanceof Error ? cause.message : 'Không thể tải kho học liệu.'
  } finally {
    libraryLoading.value = false
  }
}

async function publish() {
  if (saving.value || !selected.value.length) return
  saving.value = true
  status.value = ''
  dialogError.value = ''
  const previous = [...selected.value]
  try {
    for (const item of previous) {
      await apiRequest(`${props.endpoint}/${item}/publish`, { method: 'POST' })
      selected.value = selected.value.filter(current => current !== item)
    }
    picker.value?.close()
    status.value = 'Đã thêm học liệu vào lớp.'
  } catch (cause) {
    dialogError.value = cause instanceof Error ? cause.message : 'Không thể thêm học liệu.'
  } finally {
    if (selected.value.length !== previous.length) await load()
    saving.value = false
  }
}

function askRemove(item: ReturnType<typeof entries>[number]) {
  removing.value = item
  dialogError.value = ''
  confirmation.value?.showModal()
}

async function remove() {
  if (saving.value || !removing.value) return
  saving.value = true
  status.value = ''
  dialogError.value = ''
  try {
    await apiRequest(`${props.endpoint}/${key(removing.value)}/publish`, { method: 'DELETE' })
    confirmation.value?.close()
    status.value = 'Đã gỡ học liệu khỏi lớp.'
    await load()
  } catch (cause) {
    dialogError.value = cause instanceof Error ? cause.message : 'Không thể gỡ học liệu.'
  } finally {
    saving.value = false
  }
}

async function lessonSaved(message: string) {
  status.value = message
  await load()
}

function createLesson() {
  lessonDialog.value?.startCreate()
}

function openUpload() {
  uploads.value = []
  uploadedCount.value = 0
  uploadForm.value = { title: '', description: '', topic: '' }
  dialogError.value = ''
  if (filePicker.value) filePicker.value.value = ''
  uploadDialog.value?.showModal()
}

function chooseUploads(event: Event) {
  const input = event.target as HTMLInputElement
  uploads.value = Array.from(input.files ?? [], file => ({ file }))
  uploadedCount.value = 0
}

async function uploadResources() {
  if (saving.value || !uploads.value.length) return
  saving.value = true
  status.value = ''
  dialogError.value = ''
  const single = uploads.value.length === 1 && uploadedCount.value === 0
  try {
    while (uploads.value.length) {
      const entry = uploads.value[0]
      if (!entry.fileId) {
        const data = new FormData()
        data.append('file', entry.file)
        entry.fileId = (await apiUpload<{ public_id: string }>('/api/v1/files/upload', data)).public_id
      }
      if (!entry.resourceId) {
        const stem = entry.file.name.replace(/\.[^.]+$/, '')
        const title = (single ? uploadForm.value.title.trim() : '') || (stem.length < 2 ? entry.file.name : stem).slice(0, 200)
        entry.resourceId = (await apiRequest<Resource>('/api/v1/resources', {
          method: 'POST',
          body: JSON.stringify({ ...uploadForm.value, title, teacher_file_public_id: entry.fileId }),
        })).public_id
      }
      await apiRequest(`${props.endpoint}/resources/${encodeURIComponent(entry.resourceId)}/publish`, { method: 'POST' })
      uploads.value.shift()
      uploadedCount.value += 1
    }
    uploadDialog.value?.close()
    status.value = `Đã tải lên và thêm ${uploadedCount.value} tài liệu vào lớp.`
  } catch (cause) {
    dialogError.value = cause instanceof Error ? cause.message : 'Không thể tải tài liệu.'
  } finally {
    if (uploadedCount.value) await load()
    saving.value = false
  }
}

defineExpose({ createLesson, openUpload })
</script>

<template>
  <section class="space-y-4 rounded-2xl border border-slate-200 bg-white p-4 shadow-sm sm:p-5" :aria-busy="loading">
    <header class="flex flex-wrap items-center justify-between gap-2">
      <h2 class="font-bold text-slate-900">{{ mode === 'lessons' ? 'Bài giảng trong lớp' : 'Tài liệu học tập' }}</h2>
      <div v-if="staff" class="flex flex-wrap gap-2">
        <button type="button" class="min-h-[44px] rounded-xl bg-blue-50 px-3 text-sm font-semibold text-blue-700" @click="openPicker">
          Thêm từ Kho học liệu
        </button>
        <button v-if="mode === 'lessons'" type="button" class="min-h-[44px] rounded-xl bg-blue-700 px-3 text-sm font-semibold text-white" @click="createLesson">Tạo bài giảng</button>
        <button v-else type="button" class="min-h-[44px] rounded-xl bg-blue-700 px-3 text-sm font-semibold text-white" @click="openUpload">Tải tài liệu</button>
      </div>
    </header>
    <p v-if="status" role="status" class="text-sm text-emerald-800">{{ status }}</p>
    <p v-if="loading" role="status" class="text-sm text-slate-600">Đang tải học liệu…</p>
    <div v-else-if="error" role="alert" class="text-sm text-red-700">
      {{ error }}
      <button type="button" class="min-h-[44px] px-2 font-semibold underline" @click="load">Thử lại</button>
    </div>
    <p v-else-if="!published.length" class="text-sm text-slate-600">{{ mode === 'lessons' ? 'Chưa có bài giảng.' : 'Chưa có tài liệu.' }}</p>
    <ul v-else class="space-y-2">
      <li v-for="item in published" :key="key(item)" class="flex flex-wrap items-start justify-between gap-2 rounded-xl border border-slate-200 p-3">
        <div class="flex min-w-0 flex-1 items-start gap-3 break-words">
          <span v-if="item.kind === 'resources'" class="mt-0.5 inline-flex shrink-0 rounded-lg px-2 py-1 text-[11px] font-extrabold" :class="extBadge(item.file_name).cls">
            {{ extBadge(item.file_name).label }}
          </span>
          <span v-else-if="item.lesson_type === 'DOCUMENT'" class="mt-0.5 inline-flex shrink-0 rounded-lg bg-indigo-100 px-2 py-1 text-[11px] font-bold text-indigo-700">
            📚 Giáo trình
          </span>
          <div class="min-w-0 flex-1">
            <h3 class="font-semibold text-slate-900">{{ item.title }}</h3>
            <div v-if="item.kind === 'lessons'" class="mt-1 flex flex-wrap items-center gap-2 text-xs text-slate-600">
              <span v-if="item.topic" class="rounded-full bg-slate-100 px-2 py-0.5 font-medium">{{ item.topic }}</span>
              <span v-if="item.teaching_date">Ngày dạy: {{ item.teaching_date.split('-').reverse().join('/') }}</span>
              <span v-if="item.teacher_name">GV: {{ item.teacher_name }}</span>
              <span v-if="item.has_video" class="rounded-full bg-violet-50 px-2 py-0.5 font-medium text-violet-700">🎥 Video</span>
              <span v-if="item.attachment_count" class="rounded-full bg-blue-50 px-2 py-0.5 font-medium text-blue-700">📎 {{ item.attachment_count }} tệp</span>
              <span v-if="item.status === 'DRAFT'" class="rounded-full bg-amber-100 px-2 py-0.5 font-semibold text-amber-800">Bản nháp</span>
            </div>
            <template v-else>
              <p class="text-xs text-slate-600">{{ item.file_name }}</p>
              <p class="mt-1 text-xs text-slate-600">{{ mediaDetails(item) }}</p>
            </template>
            <p v-if="item.description" class="mt-1 whitespace-pre-wrap text-sm text-slate-700">{{ item.description }}</p>
          </div>
        </div>
        <div class="flex flex-wrap gap-2">
          <button v-if="item.kind === 'lessons'" type="button" class="min-h-[44px] rounded-xl bg-blue-50 px-3 text-sm font-semibold text-blue-700"
            @click="lessonDialog?.open(item.public_id)">{{ item.lesson_type === 'DOCUMENT' ? 'Xem giáo trình' : 'Mở bài giảng' }}</button>
          <button v-if="item.kind === 'lessons' && item.can_edit" type="button" class="min-h-[44px] rounded-xl bg-slate-100 px-3 text-sm font-semibold text-slate-700"
            @click="lessonDialog?.open(item.public_id, true)">Sửa</button>
          <template v-if="item.kind === 'resources' && item.has_file">
            <a v-if="previewTypes.has(item.mime_type)" :href="`${endpoint}/${key(item)}/file?preview=true`" target="_blank" rel="noopener" class="inline-flex min-h-[44px] items-center rounded-xl bg-blue-50 px-3 text-sm font-semibold text-blue-700">Xem online</a>
            <a :href="`${endpoint}/${key(item)}/file`" :download="item.file_name" class="inline-flex min-h-[44px] items-center rounded-xl bg-blue-50 px-3 text-sm font-semibold text-blue-700">Tải xuống</a>
          </template>
          <button v-if="item.kind === 'resources' && item.can_edit" type="button"
            class="min-h-[44px] rounded-xl bg-blue-50 px-3 text-sm font-semibold text-blue-700"
            :aria-label="`Sửa ${item.title}`" @click="editResource(item)">Sửa</button>
          <button v-if="staff" type="button" :aria-label="`Gỡ ${item.title}`" class="min-h-[44px] px-3 text-sm font-semibold text-amber-800" @click="askRemove(item)">Gỡ</button>
          <button v-if="item.kind === 'lessons' && item.can_edit" type="button" :aria-label="`Xóa ${item.title}`" class="min-h-[44px] px-3 text-sm font-semibold text-red-700" @click="askDeleteLesson(item)">Xóa</button>
        </div>
      </li>
    </ul>
    <dialog ref="resourceEditor" aria-labelledby="class-resource-edit" class="m-auto max-h-[90vh] w-[calc(100%-2rem)] max-w-xl overflow-y-auto rounded-2xl bg-white p-5 shadow-xl backdrop:bg-slate-900/50" @cancel="saving && $event.preventDefault()">
      <form class="space-y-3" @submit.prevent="saveResource">
        <h2 id="class-resource-edit" class="font-bold text-slate-900">Sửa tài liệu</h2>
        <label class="grid gap-1 text-sm">Tiêu đề <input v-model.trim="resourceDraft.title" required minlength="2" maxlength="200" class="min-h-[44px] rounded-lg border px-3"></label>
        <label class="grid gap-1 text-sm">Chủ đề <input v-model.trim="resourceDraft.topic" maxlength="100" class="min-h-[44px] rounded-lg border px-3"></label>
        <label class="grid gap-1 text-sm">Mô tả <textarea v-model.trim="resourceDraft.description" rows="3" maxlength="1000" class="rounded-lg border p-3" /></label>
        <p v-if="dialogError" role="alert" class="text-sm text-red-700">{{ dialogError }}</p>
        <div class="flex flex-wrap justify-end gap-2">
          <button type="button" :disabled="saving" class="min-h-[44px] rounded-lg border px-3 text-sm font-semibold" @click="resourceEditor?.close()">Hủy</button>
          <button type="submit" :disabled="saving" class="min-h-[44px] rounded-lg bg-blue-700 px-3 text-sm font-semibold text-white">Lưu tài liệu</button>
        </div>
      </form>
    </dialog>
    <dialog ref="picker" aria-labelledby="class-material-picker" class="m-auto max-h-[90vh] w-[calc(100%-2rem)] max-w-xl rounded-2xl bg-white p-5 shadow-xl backdrop:bg-slate-900/50" @cancel="saving && $event.preventDefault()">
      <form class="space-y-3" @submit.prevent="publish">
        <h2 id="class-material-picker" class="font-bold text-slate-900">Thêm từ Kho học liệu</h2>
        <p v-if="dialogError" role="alert" class="text-sm text-red-700">{{ dialogError }}</p>
        <p v-if="libraryLoading" role="status" class="text-sm text-slate-600">Đang tải kho học liệu…</p>
        <template v-else>
          <input v-model="search" type="search" aria-label="Tìm trong Kho học liệu" placeholder="Tìm theo tên" class="w-full rounded-lg border p-2.5 text-sm" />
          <p v-if="!choices.length" class="text-sm text-slate-600">Không tìm thấy học liệu để thêm.</p>
          <label v-for="item in choices" :key="key(item)" class="flex min-h-[44px] items-center gap-2 border-b text-sm">
            <input v-model="selected" type="checkbox" :value="key(item)" :disabled="saving" /> {{ item.title }}
          </label>
        </template>
        <div class="flex flex-wrap justify-end gap-2">
          <button type="button" :disabled="saving" class="min-h-[44px] px-3" @click="picker?.close()">Hủy</button>
          <button :disabled="saving || libraryLoading || !selected.length" class="min-h-[44px] rounded-xl bg-blue-700 px-3 font-semibold text-white disabled:opacity-60">Thêm vào lớp</button>
        </div>
      </form>
    </dialog>
    <dialog ref="confirmation" aria-labelledby="class-material-remove" class="m-auto w-[calc(100%-2rem)] max-w-md rounded-2xl bg-white p-5 shadow-xl backdrop:bg-slate-900/50" @cancel="saving && $event.preventDefault()">
      <h2 id="class-material-remove" class="font-bold">Gỡ học liệu khỏi lớp?</h2>
      <p class="mt-2 break-words text-sm text-slate-600">{{ removing?.title }} vẫn có trong Kho học liệu.</p>
      <p v-if="dialogError" role="alert" class="mt-2 text-sm text-red-700">{{ dialogError }}</p>
      <div class="mt-3 flex flex-wrap justify-end gap-2">
        <button type="button" autofocus :disabled="saving" class="min-h-[44px] px-3" @click="confirmation?.close()">Hủy</button>
        <button type="button" :disabled="saving" class="min-h-[44px] rounded-xl bg-red-700 px-3 font-semibold text-white disabled:opacity-60" @click="remove">Xác nhận gỡ</button>
      </div>
    </dialog>
    <dialog ref="uploadDialog" aria-labelledby="class-resource-upload" class="m-auto max-h-[90vh] w-[calc(100%-2rem)] max-w-lg overflow-y-auto rounded-2xl bg-white p-5 shadow-xl backdrop:bg-slate-900/50" @cancel="saving && $event.preventDefault()">
      <form class="space-y-3 text-sm" @submit.prevent="uploadResources">
        <h2 id="class-resource-upload" class="font-bold">Tải tài liệu vào lớp</h2>
        <p v-if="dialogError" role="alert" class="text-red-700">{{ dialogError }}</p>
        <p v-if="uploadedCount" role="status">Đã thêm {{ uploadedCount }} tài liệu.</p>
        <label class="block space-y-1">Tệp tài liệu
          <input ref="filePicker" type="file" multiple :disabled="saving"
            accept=".pdf,.doc,.docx,.xls,.xlsx,.ppt,.pptx,.txt,.csv,.jpg,.jpeg,.png,.webp,.gif,.mp3,.wav,.ogg,.m4a,.aac,.mp4,.webm,.mov,.zip,.rar,.7z"
            class="block w-full rounded-lg border p-2" @change="chooseUploads">
          <span class="block text-xs text-slate-500">Hỗ trợ PDF, Word, Excel, PowerPoint, ảnh, video, âm thanh, ZIP (tối đa 50 MiB/tệp).</span>
        </label>
        <ul v-if="uploads.length" class="space-y-1">
          <li v-for="(entry, idx) in uploads" :key="`${entry.file.name}-${idx}`" class="flex items-center justify-between gap-2 rounded-lg bg-slate-50 px-3 py-1.5 text-xs">
            <span class="min-w-0 truncate">{{ entry.file.name }} ({{ sizeFormat.format(entry.file.size / 1024) }} KiB)</span>
            <button type="button" :disabled="saving" class="min-h-[36px] shrink-0 px-2 font-semibold text-red-700" @click="uploads.splice(idx, 1)">✕</button>
          </li>
        </ul>
        <label v-if="uploads.length === 1 && uploadedCount === 0" class="block space-y-1">Tiêu đề
          <input v-model="uploadForm.title" maxlength="200" placeholder="Dùng tên tệp khi để trống" :disabled="saving" class="block min-h-[44px] w-full rounded-lg border px-2">
        </label>
        <label class="block space-y-1">Chủ đề
          <input v-model="uploadForm.topic" maxlength="100" :disabled="saving" class="block min-h-[44px] w-full rounded-lg border px-2">
        </label>
        <label class="block space-y-1">Mô tả
          <textarea v-model="uploadForm.description" rows="2" maxlength="1000" :disabled="saving" class="block w-full rounded-lg border p-2" />
        </label>
        <div class="flex flex-wrap justify-end gap-2">
          <button type="button" :disabled="saving" class="min-h-[44px] px-3" @click="uploadDialog?.close()">Hủy</button>
          <button type="submit" :disabled="saving || !uploads.length" class="min-h-[44px] rounded-xl bg-blue-700 px-3 font-semibold text-white disabled:opacity-60">
            {{ saving ? 'Đang tải lên…' : 'Tải lên và thêm vào lớp' }}
          </button>
        </div>
      </form>
    </dialog>
    <dialog ref="deleteLessonDialog" aria-labelledby="class-lesson-delete" class="m-auto w-[calc(100%-2rem)] max-w-md rounded-2xl bg-white p-5 shadow-xl backdrop:bg-slate-900/50" @cancel="saving && $event.preventDefault()">
      <h2 id="class-lesson-delete" class="font-bold text-red-700">Xóa bài giảng vĩnh viễn?</h2>
      <p class="mt-2 break-words text-sm text-slate-600">Bài giảng “{{ deletingLesson?.title }}” sẽ bị xóa khỏi lớp và Kho học liệu.</p>
      <p v-if="dialogError" role="alert" class="mt-2 text-sm text-red-700">{{ dialogError }}</p>
      <div class="mt-3 flex flex-wrap justify-end gap-2">
        <button type="button" autofocus :disabled="saving" class="min-h-[44px] px-3" @click="deleteLessonDialog?.close()">Hủy</button>
        <button type="button" :disabled="saving" class="min-h-[44px] rounded-xl bg-red-700 px-3 font-semibold text-white disabled:opacity-60" @click="confirmDeleteLesson">Xác nhận xóa</button>
      </div>
    </dialog>
    <ClassLessonDialog ref="lessonDialog" :endpoint="endpoint" @saved="lessonSaved" />
  </section>
</template>

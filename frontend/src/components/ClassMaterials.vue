<script setup lang="ts">
import { computed, ref, watch } from 'vue'
import { apiRequest } from '../services/api'

interface Lesson {
  public_id: string
  title: string
  lesson_type: string
  description: string | null
  topic: string | null
}

interface Resource {
  public_id: string
  title: string
  description: string | null
  file_name: string
  mime_type: string
  file_size_bytes: number
  file_public_id: string | null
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
const removing = ref<ReturnType<typeof entries>[number]>()
const previewTypes = new Set([
  'application/pdf', 'image/jpeg', 'image/png', 'image/gif', 'image/webp',
  'audio/mpeg', 'audio/wav', 'audio/mp4', 'audio/ogg',
  'video/mp4', 'video/webm', 'video/quicktime',
])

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

function fileUrl(publicId: string) {
  return `/api/v1/files/${encodeURIComponent(publicId)}/download`
}
</script>

<template>
  <section class="space-y-4 rounded-2xl border border-slate-200 bg-white p-4 shadow-sm sm:p-5" :aria-busy="loading">
    <header class="flex flex-wrap items-center justify-between gap-2">
      <h2 class="font-bold text-slate-900">{{ mode === 'lessons' ? 'Bài giảng trong lớp' : 'Tài liệu học tập' }}</h2>
      <button v-if="staff" type="button" class="min-h-[44px] rounded-xl bg-blue-50 px-3 text-sm font-semibold text-blue-700" @click="openPicker">
        Thêm từ Kho học liệu
      </button>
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
        <div class="min-w-0 flex-1 break-words">
          <h3 class="font-semibold text-slate-900">{{ item.title }}</h3>
          <p class="text-xs text-slate-600">{{ item.kind === 'lessons' ? item.topic || item.lesson_type : item.file_name }}</p>
          <p v-if="item.description" class="mt-1 whitespace-pre-wrap text-sm text-slate-700">{{ item.description }}</p>
        </div>
        <div class="flex flex-wrap gap-2">
          <template v-if="item.kind === 'resources' && item.file_public_id">
            <a v-if="previewTypes.has(item.mime_type)" :href="fileUrl(item.file_public_id)" target="_blank" rel="noopener" class="inline-flex min-h-[44px] items-center rounded-xl bg-blue-50 px-3 text-sm font-semibold text-blue-700">Xem online</a>
            <a :href="fileUrl(item.file_public_id)" :download="item.file_name" class="inline-flex min-h-[44px] items-center rounded-xl bg-blue-50 px-3 text-sm font-semibold text-blue-700">Tải xuống</a>
          </template>
          <button v-if="staff" type="button" :aria-label="`Gỡ ${item.title}`" class="min-h-[44px] px-3 text-sm font-semibold text-red-700" @click="askRemove(item)">Gỡ</button>
        </div>
      </li>
    </ul>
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
  </section>
</template>

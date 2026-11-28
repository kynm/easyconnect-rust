<script setup lang="ts">
import { computed, ref } from 'vue'
import DOMPurify from 'dompurify'
import MarkdownIt from 'markdown-it'
import { apiRequest } from '../services/api'
import { uploadTeacherFiles, type TeacherUpload } from '../services/teacherUploads'

interface Attachment { index: number; name: string; size?: number | null; preview: boolean; file_public_id: string | null; legacy_key: string | null }

interface Lesson {
  public_id: string
  title: string
  topic: string | null
  description: string | null
  teaching_date: string | null
  teacher_name?: string | null
  published_at?: string | null
  content: string
  video_url: string | null
  attachments: Attachment[]
  status: string
  can_edit: boolean
}

const props = defineProps<{ endpoint: string }>()
const emit = defineEmits<{ saved: [message: string] }>()
const dialog = ref<HTMLDialogElement>()
const body = ref<HTMLTextAreaElement>()
const lesson = ref<Lesson>()
const loading = ref(false)
const saving = ref(false)
const editing = ref(false)
const previewing = ref(false)
const error = ref('')
const uploads = ref<TeacherUpload[]>([])
const removed = ref<Attachment[]>([])
const markdown = new MarkdownIt({ html: false, linkify: true })
const fields = 'min-h-[44px] w-full rounded-xl border border-slate-300 px-3 py-2 text-sm'
const button = 'min-h-[44px] rounded-xl border border-slate-200 px-3 text-sm font-semibold'
const today = () => new Intl.DateTimeFormat('sv-SE', { timeZone: 'Asia/Ho_Chi_Minh' }).format(new Date())
const empty = () => ({ title: '', topic: '', description: '', teaching_date: today(), content: '', video_url: '', status: 'PUBLISHED' })
const form = ref(empty())
const rendered = computed(() => DOMPurify.sanitize(markdown.render(editing.value ? form.value.content : lesson.value?.content ?? '')))
const media = computed(() => {
  const link = lesson.value?.video_url
  if (!link) return
  try {
    const url = new URL(link)
    let embedUrl = ''
    const host = url.hostname.toLowerCase().replace(/^www\./, '')
    if (host === 'youtu.be' || host === 'youtube.com' || host === 'm.youtube.com') {
      const videoId = host === 'youtu.be' ? url.pathname.split('/')[1]
        : url.searchParams.get('v') ?? url.pathname.match(/^\/(?:embed|v|shorts)\/([\w-]+)/)?.[1]
      if (videoId && /^[\w-]{11}$/.test(videoId)) embedUrl = `https://www.youtube-nocookie.com/embed/${videoId}`
    } else if (host === 'vimeo.com' || host === 'player.vimeo.com') {
      const id = url.pathname.match(/\/(\d+)\/?$/)?.[1]
      if (id) embedUrl = `https://player.vimeo.com/video/${id}`
    } else if (host === 'drive.google.com') {
      const id = url.pathname.match(/^\/file\/d\/([\w-]+)/)?.[1]
      if (id) embedUrl = `https://drive.google.com/file/d/${id}/preview`
    }
    return { url: link, embedUrl }
  } catch {
    return undefined
  }
})

function startCreate() {
  uploads.value = []
  removed.value = []
  lesson.value = undefined
  loading.value = false
  error.value = ''
  previewing.value = false
  editing.value = true
  form.value = empty()
  dialog.value?.showModal()
}

async function open(publicId: string, editImmediately = false) {
  lesson.value = undefined
  error.value = ''
  loading.value = true
  editing.value = false
  previewing.value = false
  dialog.value?.showModal()
  try {
    lesson.value = await apiRequest<Lesson>(`${props.endpoint}/lessons/${encodeURIComponent(publicId)}`, { cache: 'no-store' })
    if (editImmediately && lesson.value?.can_edit) startEdit()
  } catch (cause) {
    error.value = cause instanceof Error ? cause.message : 'Không thể mở bài giảng.'
  } finally {
    loading.value = false
  }
}

function formatSize(bytes?: number | null) {
  if (!bytes) return ''
  if (bytes >= 1048576) return `${(bytes / 1048576).toFixed(1)} MiB`
  if (bytes >= 1024) return `${(bytes / 1024).toFixed(1)} KiB`
  return `${bytes} B`
}

function startEdit() {
  const current = lesson.value
  if (!current?.can_edit) return
  uploads.value = []
  removed.value = []
  form.value = {
    title: current.title, topic: current.topic ?? '', description: current.description ?? '',
    teaching_date: current.teaching_date ?? today(), content: current.content, video_url: current.video_url ?? '',
    status: current.status === 'DRAFT' ? 'DRAFT' : 'PUBLISHED',
  }
  editing.value = true
}

function chooseFiles(event: Event) {
  const input = event.target as HTMLInputElement
  const incoming = [...(input.files ?? [])]
  input.value = ''
  if (incoming.some(file => file.size === 0 || file.size > 50 * 1024 * 1024) || uploads.value.length + incoming.length > 50) {
    error.value = 'Mỗi tệp phải lớn hơn 0 và không vượt 50 MiB. Mỗi lần lưu thêm tối đa 50 tệp.'
    return
  }
  error.value = ''
  uploads.value.push(...incoming.map(file => ({ file })))
}

function attachmentUrl(file: Attachment, download = false) {
  const target = file.file_public_id ? `files/${encodeURIComponent(file.file_public_id)}` : String(file.index)
  return `${props.endpoint}/lessons/${lesson.value?.public_id}/attachments/${target}${download ? '?download=true' : ''}`
}

function insertFormat(before: string, after: string, placeholder: string) {
  const input = body.value
  if (!input) return
  const start = input.selectionStart
  const end = input.selectionEnd
  const selected = input.value.slice(start, end) || placeholder
  input.setRangeText(before + selected + after, start, end, 'end')
  form.value.content = input.value
  input.focus()
  input.setSelectionRange(start + before.length, start + before.length + selected.length)
}

async function save() {
  if (saving.value) return
  saving.value = true
  error.value = ''
  const current = lesson.value
  const url = current ? `${props.endpoint}/lessons/${encodeURIComponent(current.public_id)}` : `${props.endpoint}/lessons`
  try {
    const add_file_public_ids = await uploadTeacherFiles(uploads.value, 'LESSON')
    await apiRequest(url, { method: current ? 'PATCH' : 'POST', body: JSON.stringify({
      ...form.value, add_file_public_ids,
      remove_file_public_ids: removed.value.flatMap(file => file.file_public_id ? [file.file_public_id] : []),
      remove_legacy_keys: removed.value.flatMap(file => file.legacy_key && !file.file_public_id ? [file.legacy_key] : []),
    }) })
    dialog.value?.close()
    emit('saved', form.value.status === 'DRAFT' ? 'Đã lưu bài giảng ở trạng thái nháp.' : 'Đã lưu bài giảng.')
  } catch (cause) {
    error.value = cause instanceof Error ? cause.message : 'Không thể lưu bài giảng.'
  } finally {
    saving.value = false
  }
}

defineExpose({ open, startCreate })
</script>

<template>
  <dialog ref="dialog" aria-labelledby="lesson-dialog-title" class="m-auto max-h-[90vh] w-[calc(100%-2rem)] max-w-3xl overflow-y-auto rounded-2xl bg-white p-4 shadow-xl backdrop:bg-slate-900/50 sm:p-6"
    @cancel="saving && $event.preventDefault()">
    <header class="mb-4 flex items-start justify-between gap-3">
      <h2 id="lesson-dialog-title" class="min-w-0 break-words text-lg font-bold text-slate-900">
        {{ editing ? lesson ? 'Sửa bài giảng' : 'Tạo bài giảng' : lesson?.title || 'Chi tiết bài giảng' }}
      </h2>
      <button type="button" :class="button" :disabled="saving || loading" @click="dialog?.close()">Đóng</button>
    </header>
    <p v-if="loading" role="status" class="text-sm text-slate-600">Đang tải bài giảng…</p>
    <p v-if="error" role="alert" class="mb-3 text-sm text-red-700">{{ error }}</p>
    <form v-if="editing" class="grid gap-3 text-sm sm:grid-cols-2" @submit.prevent="save">
      <label class="space-y-1 sm:col-span-2">Tiêu đề bài giảng
        <input v-model="form.title" :class="fields" required minlength="3" maxlength="200">
      </label>
      <label class="space-y-1">Chủ đề <input v-model="form.topic" :class="fields" maxlength="100"></label>
      <label class="space-y-1">Ngày dạy <input v-model="form.teaching_date" type="date" :class="fields" required></label>
      <label class="space-y-1 sm:col-span-2">Mô tả ngắn <textarea v-model="form.description" :class="fields" maxlength="1000" rows="2" /></label>
      <div class="space-y-2 sm:col-span-2">
        <label for="lesson-markdown">Nội dung chi tiết (Markdown)</label>
        <div class="flex flex-wrap gap-2" role="group" aria-label="Định dạng Markdown">
          <button :class="button" type="button" @click="insertFormat('**', '**', 'Văn bản')"><strong>Đậm</strong></button>
          <button :class="button" type="button" @click="insertFormat('*', '*', 'Văn bản')"><em>Nghiêng</em></button>
          <button :class="button" type="button" @click="insertFormat('\n### ', '\n', 'Tiêu đề')">Tiêu đề</button>
          <button :class="button" type="button" @click="insertFormat('\n- ', '\n', 'Mục')">Danh sách</button>
          <button :class="button" type="button" @click="insertFormat('[', '](https://)', 'Liên kết')">Liên kết</button>
          <button :class="button" type="button" :aria-pressed="previewing" @click="previewing = !previewing">Xem trước</button>
        </div>
        <textarea id="lesson-markdown" ref="body" v-model="form.content" rows="6" required minlength="5" :class="[fields, 'font-mono']" />
        <div v-if="previewing" class="lesson-markdown rounded-xl border bg-slate-50 p-3" aria-label="Xem trước bài giảng" v-html="rendered"></div>
      </div>
      <label class="space-y-1">Video / Link bài giảng <input v-model="form.video_url" type="url" :class="fields"></label>
      <fieldset class="space-y-2 rounded-xl border p-3 sm:col-span-2">
        <legend class="px-1 font-semibold">Tệp bài giảng</legend>
        <label class="block">Thêm tệp đính kèm
          <input type="file" multiple :disabled="saving" class="mt-1 min-h-[44px] w-full text-sm" @change="chooseFiles">
        </label>
        <ul class="space-y-1">
          <li v-for="file in lesson?.attachments.filter(file => !removed.includes(file))" :key="file.index" class="flex flex-wrap items-center justify-between gap-2">
            <span class="break-all">{{ file.name }}</span>
            <button v-if="file.file_public_id || file.legacy_key" type="button" :class="button" :disabled="saving" @click="removed.push(file)">Gỡ liên kết tệp</button>
          </li>
          <li v-for="(entry, index) in uploads" :key="index" class="flex flex-wrap items-center justify-between gap-2">
            <span class="break-all">{{ entry.file.name }}</span>
            <button type="button" :class="button" :disabled="saving" @click="uploads.splice(index, 1)">Bỏ tệp mới</button>
          </li>
        </ul>
      </fieldset>
      <label class="space-y-1">Trạng thái
        <select v-model="form.status" :class="fields"><option value="PUBLISHED">Xuất bản</option><option value="DRAFT">Bản nháp</option></select>
      </label>
      <div class="flex flex-wrap justify-end gap-2 sm:col-span-2">
        <button type="button" :class="button" :disabled="saving" @click="lesson ? editing = false : dialog?.close()">Hủy</button>
        <button type="submit" :disabled="saving" class="min-h-[44px] rounded-xl bg-blue-700 px-4 font-semibold text-white disabled:opacity-60">Lưu bài giảng</button>
      </div>
    </form>
    <div v-else-if="lesson" class="space-y-4">
      <dl class="flex flex-wrap gap-4 rounded-xl bg-slate-50 p-3 text-sm">
        <div v-if="lesson.teacher_name"><dt class="font-semibold">Giáo viên</dt><dd>{{ lesson.teacher_name }}</dd></div>
        <div v-if="lesson.topic"><dt class="font-semibold">Chủ đề</dt><dd>{{ lesson.topic }}</dd></div>
        <div v-if="lesson.teaching_date"><dt class="font-semibold">Ngày dạy</dt><dd><time :datetime="lesson.teaching_date">{{ lesson.teaching_date.split('-').reverse().join('/') }}</time></dd></div>
        <div v-if="lesson.published_at"><dt class="font-semibold">Ngày đăng</dt><dd><time :datetime="lesson.published_at">{{ new Date(lesson.published_at).toLocaleDateString('vi-VN') }}</time></dd></div>
        <div v-if="lesson.status === 'DRAFT'"><dt class="font-semibold">Trạng thái</dt><dd>Bản nháp</dd></div>
      </dl>
      <p v-if="lesson.description" class="whitespace-pre-wrap break-words text-sm text-slate-700">{{ lesson.description }}</p>
      <div v-if="lesson.content" class="lesson-markdown space-y-2 text-sm text-slate-800" v-html="rendered"></div>
      <section v-if="media" aria-labelledby="lesson-video-title" class="space-y-2">
        <h3 id="lesson-video-title" class="font-semibold">Video bài giảng</h3>
        <iframe v-if="media.embedUrl" :src="media.embedUrl" title="Video bài giảng" class="aspect-video w-full rounded-xl" loading="lazy" referrerpolicy="no-referrer" allowfullscreen></iframe>
        <a :href="media.url" target="_blank" rel="noopener noreferrer" class="inline-flex min-h-[44px] items-center text-sm font-semibold text-blue-700">Mở liên kết video</a>
      </section>
      <ul v-if="lesson.attachments.length" aria-label="Tệp bài giảng" class="space-y-1">
        <li v-for="file in lesson.attachments" :key="file.index" class="flex flex-wrap items-center gap-x-3 rounded-lg bg-slate-50 px-3">
          <span class="min-w-0 break-all text-sm">{{ file.name }}<span v-if="file.size" class="ml-1 text-xs text-slate-500">({{ formatSize(file.size) }})</span></span>
          <a v-if="file.preview" :href="attachmentUrl(file)" target="_blank" rel="noopener" class="inline-flex min-h-[44px] items-center text-sm font-semibold text-blue-700">Xem online</a>
          <a :href="attachmentUrl(file, true)" class="inline-flex min-h-[44px] items-center text-sm font-semibold text-blue-700">Tải xuống</a>
        </li>
      </ul>
      <button v-if="lesson.can_edit" type="button" :class="button" @click="startEdit">Sửa bài giảng</button>
    </div>
  </dialog>
</template>

<style scoped>
.lesson-markdown { overflow-wrap: anywhere }
.lesson-markdown :deep(h1), .lesson-markdown :deep(h2), .lesson-markdown :deep(h3) { margin-top: 0.75rem; font-weight: 700 }
.lesson-markdown :deep(ul), .lesson-markdown :deep(ol) { padding-inline-start: 1.5rem; list-style: revert }
.lesson-markdown :deep(a) { color: #1d4ed8; text-decoration: underline }
.lesson-markdown :deep(pre) { max-width: 100%; overflow: auto; padding: 0.75rem; border-radius: 0.5rem; background: #f1f5f9 }
.lesson-markdown :deep(img) { max-width: 100%; height: auto }
</style>

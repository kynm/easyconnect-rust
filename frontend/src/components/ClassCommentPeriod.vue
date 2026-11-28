<script setup lang="ts">
import { computed, onUnmounted, ref } from 'vue'
import { apiRequest } from '../services/api'
import { renderCommentImages } from '../services/commentImages'

interface Student {
  user_public_id: string
  name: string
}

interface Comment {
  public_id: string
  student_public_id: string
  period_type: string
  period_key: string
  title: string | null
  comment_date: string | null
  comment: string | null
}

const props = defineProps<{ endpoint: string; className: string; students: Student[]; comments: Comment[] }>()
const emit = defineEmits<{ saved: [] }>()
const dialog = ref<HTMLDialogElement>()
const historyDialog = ref<HTMLDialogElement>()
const exportDialog = ref<HTMLDialogElement>()
const today = new Intl.DateTimeFormat('sv-SE', { timeZone: 'Asia/Ho_Chi_Minh' }).format(new Date())
const period = ref({ period_type: 'MONTHLY', period_key: today.slice(0, 7), title: '', comment_date: today })
const values = ref<Record<string, string>>({})
const dirty = ref(new Set<string>())
const saving = ref(false)
const autoSave = ref(true)
const status = ref('')
const error = ref('')
const history = ref<Comment[]>([])
const historyStudent = ref<Student>()
const historyBusy = ref(false)
const historyError = ref('')
const images = ref<{ blob: Blob; url: string }[]>([])
const imageIndex = ref(0)
const imageName = ref('nhan-xet')
const exportBusy = ref(false)
const exportNotice = ref('')
const exportError = ref('')
const field = 'min-h-[44px] rounded-xl border border-slate-300 px-3 py-2 text-sm'
const button = 'min-h-[44px] rounded-xl border border-slate-300 px-3 text-sm font-semibold text-blue-700 disabled:opacity-50'
const types = { MONTHLY: 'Hàng tháng', WEEKLY: 'Hàng tuần', MID_TERM: 'Giữa kỳ', END_TERM: 'Cuối kỳ', SEMESTER: 'Học kỳ', CUSTOM: 'Tùy chọn' }
const serverPeriods = ref<{ period_key: string; period_type: string; title: string | null; comment_date: string | null }[]>([])
const studentSearch = ref('')
const normalizeText = (v: string) => v.trim().toLocaleLowerCase('vi').normalize('NFD').replace(/\p{Diacritic}/gu, '').replaceAll('đ', 'd')
const filteredStudents = computed(() => {
  const q = normalizeText(studentSearch.value)
  return q ? props.students.filter(s => normalizeText(s.name).includes(q)) : props.students
})
const available = computed(() => {
  const map = new Map<string, { period_key: string; title: string | null }>()
  for (const p of serverPeriods.value) map.set(p.period_key, { period_key: p.period_key, title: p.title })
  for (const row of props.comments) if (!map.has(row.period_key)) map.set(row.period_key, { period_key: row.period_key, title: row.title })
  return Array.from(map.values())
})
let timer: ReturnType<typeof setTimeout> | undefined

async function loadPeriod() {
  status.value = ''
  error.value = ''
  const key = period.value.period_key.trim()
  let existing = props.comments.filter(row => row.period_key === key)
  if (key) {
    try {
      existing = await apiRequest<Comment[]>(`${props.endpoint}/comments?period_key=${encodeURIComponent(key)}`, { cache: 'no-store' })
    } catch {
      // Fallback to already loaded comments
    }
  }
  values.value = Object.fromEntries(existing.map(row => [row.student_public_id, row.comment ?? '']))
  const row = existing[0]
  if (row) {
    period.value.period_type = row.period_type ?? 'MONTHLY'
    period.value.title = row.title ?? ''
    period.value.comment_date = row.comment_date ?? today
  }
}

async function open() {
  dialog.value?.showModal()
  try {
    serverPeriods.value = await apiRequest<{ period_key: string; period_type: string; title: string | null; comment_date: string | null }[]>(
      `${props.endpoint}/comments/periods`, { cache: 'no-store' }
    )
  } catch {
    serverPeriods.value = []
  }
  await loadPeriod()
}

async function copyText(student: Student) {
  const text = values.value[student.user_public_id]?.trim()
  if (!text) return
  try {
    await navigator.clipboard.writeText(`${student.name}: ${text}`)
    status.value = `Đã sao chép nhận xét của ${student.name}.`
  } catch {
    status.value = 'Không thể sao chép tự động.'
  }
}

function discard() {
  clearTimeout(timer)
  dirty.value.clear()
  loadPeriod()
}

function schedule() {
  clearTimeout(timer)
  if (autoSave.value) timer = setTimeout(() => void save(), 1200)
}

function change(student: string, event: Event) {
  setComment(student, (event.target as HTMLTextAreaElement).value)
}

function setComment(student: string, value: string) {
  values.value[student] = value
  dirty.value.add(student)
  status.value = 'Có thay đổi chưa lưu.'
  schedule()
}

function reuseComment(row: Comment) {
  if (!period.value.period_key.trim() || !row.comment?.trim() || row.period_key === period.value.period_key) return
  setComment(row.student_public_id, row.comment)
  historyDialog.value?.close()
}

async function save() {
  clearTimeout(timer)
  if (saving.value || dirty.value.size === 0) return
  if (!period.value.period_key.trim()) {
    error.value = 'Nhập kỳ nhận xét trước khi lưu.'
    return
  }
  const comments = [...dirty.value].map(student_public_id => ({
    student_public_id, comment: values.value[student_public_id] ?? '',
  }))
  saving.value = true
  error.value = ''
  const MAX_PER_REQUEST = 40
  try {
    let saved = 0
    for (let start = 0; start < comments.length; start += MAX_PER_REQUEST) {
      const batch = comments.slice(start, start + MAX_PER_REQUEST)
      const result = await apiRequest<{ saved_count: number }>(`${props.endpoint}/comments/bulk`, {
        method: 'POST',
        body: JSON.stringify({ ...period.value, comment_date: period.value.comment_date || null, comments: batch }),
      })
      saved += result.saved_count
      for (const item of batch) {
        if (values.value[item.student_public_id] === item.comment) dirty.value.delete(item.student_public_id)
      }
    }
    status.value = `Đã lưu ${saved} nhận xét.`
    emit('saved')
    if (dirty.value.size) schedule()
  } catch (cause) {
    error.value = cause instanceof Error ? cause.message : 'Không thể lưu nhận xét.'
  } finally {
    saving.value = false
  }
}

async function showHistory(student: Student) {
  historyStudent.value = student
  historyBusy.value = true
  history.value = []
  historyError.value = ''
  historyDialog.value?.showModal()
  try {
    history.value = await apiRequest<Comment[]>(`${props.endpoint}/comments/history/${encodeURIComponent(student.user_public_id)}`)
  } catch (cause) {
    historyError.value = cause instanceof Error ? cause.message : 'Không thể tải lịch sử.'
  } finally {
    historyBusy.value = false
  }
}

function releaseImages() {
  for (const image of images.value) URL.revokeObjectURL(image.url)
  images.value = []
}

async function showImages(student?: Student) {
  releaseImages()
  imageIndex.value = 0
  exportNotice.value = ''
  exportError.value = ''
  exportBusy.value = true
  exportDialog.value?.showModal()
  const students = (student ? [student] : props.students).map(row => ({
    name: row.name, comment: values.value[row.user_public_id] ?? '',
  }))
  const prefix = student ? student.name : 'ca-lop'
  imageName.value = `nhan-xet-${prefix.trim().replace(/[^\p{L}\p{N}]+/gu, '-').slice(0, 100)}`
  const caption = [props.className, period.value.title || period.value.period_key, period.value.comment_date].filter(Boolean).join(' · ')
  try {
    const pages = await renderCommentImages(student ? 'Phiếu nhận xét học sinh' : 'Nhận xét cả lớp', caption, students)
    images.value = pages.map(blob => ({ blob, url: URL.createObjectURL(blob) }))
  } catch (cause) {
    exportError.value = cause instanceof Error ? cause.message : 'Không thể tạo ảnh nhận xét.'
  } finally {
    exportBusy.value = false
  }
}

function fileName(index: number) {
  return images.value.length === 1 ? `${imageName.value}.png` : `${imageName.value}-trang-${index + 1}.png`
}

function downloadAll() {
  images.value.forEach((image, index) => {
    const link = document.createElement('a')
    link.href = image.url
    link.download = fileName(index)
    link.click()
  })
}

async function copyImage() {
  const image = images.value[imageIndex.value]
  if (!image) return
  exportError.value = ''
  exportNotice.value = ''
  try {
    await navigator.clipboard.write([new ClipboardItem({ 'image/png': image.blob })])
    exportNotice.value = 'Đã sao chép ảnh.'
  } catch {
    exportError.value = 'Không thể sao chép ảnh. Bạn có thể tải ảnh xuống.'
  }
}

onUnmounted(() => {
  clearTimeout(timer)
  releaseImages()
})
</script>

<template>
  <button type="button" :class="button" @click="open">Nhận xét theo đợt</button>
  <dialog ref="dialog" aria-labelledby="comment-period-title" class="m-auto max-h-[90vh] w-[calc(100%-2rem)] max-w-3xl overflow-y-auto rounded-2xl bg-white p-4 shadow-xl backdrop:bg-slate-900/50 sm:p-6" @cancel="(saving || dirty.size) && $event.preventDefault()">
    <div class="space-y-4">
      <header class="flex flex-wrap items-center justify-between gap-2">
        <h3 id="comment-period-title" class="font-bold">Nhận xét theo đợt</h3>
        <button type="button" :class="button" :disabled="saving || dirty.size > 0" @click="dialog?.close()">Đóng</button>
      </header>
      <div class="grid grid-cols-1 gap-2 sm:grid-cols-2">
        <label class="grid gap-1 text-sm">Kỳ nhận xét
          <input v-model.trim="period.period_key" list="class-comment-periods" maxlength="100" :class="field" :disabled="saving || dirty.size > 0" @change="loadPeriod">
          <datalist id="class-comment-periods"><option v-for="row in available" :key="row.period_key" :value="row.period_key">{{ row.title }}</option></datalist>
        </label>
        <label class="grid gap-1 text-sm">Loại nhận xét
          <select v-model="period.period_type" :class="field" :disabled="saving">
            <option v-for="(label, type) in types" :key="type" :value="type">{{ label }}</option>
          </select>
        </label>
        <label class="grid gap-1 text-sm">Tiêu đề <input v-model.trim="period.title" maxlength="200" :class="field" :disabled="saving"></label>
        <label class="grid gap-1 text-sm">Ngày nhận xét <input v-model="period.comment_date" type="date" :class="field" :disabled="saving"></label>
      </div>
      <div class="flex flex-wrap items-center gap-3">
        <label class="flex min-h-[44px] items-center gap-2 text-sm"><input v-model="autoSave" type="checkbox" @change="schedule"> Tự động lưu</label>
        <button type="button" :class="button" :disabled="saving || dirty.size === 0" @click="save">Lưu tất cả</button>
        <button v-if="dirty.size" type="button" :class="button" :disabled="saving" @click="discard">Bỏ thay đổi chưa lưu</button>
        <button type="button" :class="button" :disabled="!students.length" @click="showImages()">Xuất ảnh cả lớp</button>
        <p role="status" class="text-sm text-slate-600">{{ saving ? 'Đang lưu…' : status }}</p>
      </div>
      <p v-if="error" role="alert" class="text-sm text-red-700">{{ error }}</p>
      <p v-if="!students.length" class="text-sm text-slate-600">Lớp chưa có học sinh đang hoạt động.</p>
      <template v-else>
        <div class="flex flex-wrap items-center justify-between gap-2">
          <input v-model="studentSearch" type="search" placeholder="Tìm học sinh..." aria-label="Tìm học sinh trong đợt nhận xét" :class="[field, 'min-w-0 flex-1']" />
          <span class="text-xs font-semibold text-slate-600">Hiển thị {{ filteredStudents.length }}/{{ students.length }} học sinh</span>
        </div>
        <ul class="divide-y divide-slate-200">
          <li v-for="student in filteredStudents" :key="student.user_public_id" class="space-y-1 py-3">
            <div class="flex flex-wrap items-center justify-between gap-2">
              <label :for="`period-comment-${student.user_public_id}`" class="font-semibold">{{ student.name }}</label>
              <div class="flex flex-wrap gap-2">
                <button v-if="values[student.user_public_id]?.trim()" type="button" :class="button" @click="copyText(student)">Copy chữ</button>
                <button type="button" :class="button" @click="showHistory(student)">Lịch sử</button>
                <button type="button" :class="button" @click="showImages(student)">Xuất ảnh</button>
              </div>
            </div>
            <textarea :id="`period-comment-${student.user_public_id}`" :value="values[student.user_public_id]" rows="2" maxlength="10000" :disabled="!period.period_key" :class="[field, 'w-full']" @input="change(student.user_public_id, $event)" />
          </li>
        </ul>
      </template>
    </div>
  </dialog>
  <dialog ref="historyDialog" aria-labelledby="comment-history-title" class="m-auto max-h-[85vh] w-[calc(100%-2rem)] max-w-lg overflow-y-auto rounded-2xl bg-white p-4 shadow-xl backdrop:bg-slate-900/50">
    <header class="flex flex-wrap items-center justify-between gap-2">
      <h3 id="comment-history-title" class="font-bold">Nhận xét của {{ historyStudent?.name }}</h3>
      <button type="button" :class="button" @click="historyDialog?.close()">Đóng</button>
    </header>
    <p v-if="historyBusy" role="status">Đang tải lịch sử…</p>
    <p v-else-if="historyError" role="alert">{{ historyError }}</p>
    <p v-else-if="!history.length">Chưa có nhận xét.</p>
    <ul v-else class="divide-y divide-slate-200">
      <li v-for="row in history" :key="row.public_id" class="space-y-1 py-3">
        <h4 class="font-semibold">{{ row.title || row.period_key }}</h4>
        <p class="whitespace-pre-wrap break-words text-sm">{{ row.comment }}</p>
        <button v-if="row.comment?.trim() && row.period_key !== period.period_key && period.period_key"
          type="button" :class="button" @click="reuseComment(row)">Dùng nhận xét này cho kỳ đang mở</button>
      </li>
    </ul>
  </dialog>
  <dialog ref="exportDialog" aria-labelledby="comment-export-title" class="m-auto max-h-[85vh] w-[calc(100%-2rem)] max-w-2xl overflow-y-auto rounded-2xl bg-white p-4 shadow-xl backdrop:bg-slate-900/50" @close="releaseImages" @cancel="exportBusy && $event.preventDefault()">
    <header class="flex flex-wrap items-center justify-between gap-2">
      <h3 id="comment-export-title" class="font-bold">Ảnh nhận xét</h3>
      <button type="button" :class="button" :disabled="exportBusy" @click="exportDialog?.close()">Đóng</button>
    </header>
    <p v-if="exportBusy" role="status">Đang tạo ảnh…</p>
    <p v-if="exportError" role="alert" class="text-sm text-red-700">{{ exportError }}</p>
    <p v-if="exportNotice" role="status" class="text-sm text-emerald-700">{{ exportNotice }}</p>
    <div v-if="images[imageIndex]" class="space-y-3 pt-3">
      <div class="flex flex-wrap items-center gap-2">
        <button v-if="images.length > 1" type="button" :class="button" :disabled="imageIndex === 0" @click="imageIndex--">Trang trước</button>
        <span v-if="images.length > 1" class="text-sm">Trang {{ imageIndex + 1 }}/{{ images.length }}</span>
        <button v-if="images.length > 1" type="button" :class="button" :disabled="imageIndex + 1 >= images.length" @click="imageIndex++">Trang sau</button>
        <button type="button" :class="button" @click="copyImage">Sao chép ảnh</button>
        <a :class="[button, 'inline-flex items-center']" :href="images[imageIndex]?.url" :download="fileName(imageIndex)">Tải ảnh</a>
        <button v-if="images.length > 1" type="button" :class="button" @click="downloadAll">Tải tất cả</button>
      </div>
      <img :src="images[imageIndex]?.url" :alt="`Ảnh nhận xét trang ${imageIndex + 1}`" class="h-auto w-full rounded-xl border border-slate-200">
    </div>
  </dialog>
</template>

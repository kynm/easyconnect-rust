<script setup lang="ts">
import { nextTick, onMounted, ref } from 'vue'
import { useRoute } from 'vue-router'
import AppShell from '../components/AppShell.vue'
import { apiRequest, apiUpload, type ClassItem } from '../services/api'

interface Attachment {
  index: number
  name: string
}

interface Essay {
  public_id: string
  class_name: string
  title: string
  status: 'DRAFT' | 'PUBLISHED' | 'CLOSED'
  max_score: string
  open_at: string | null
  due_at: string | null
  can_manage: boolean
}

interface Submission {
  public_id: string
  student_name: string
  score: string | null
  draft_score: string | null
  draft_feedback: string | null
  submitted_files: Array<{ public_id: string; filename: string; version: number }>
  feedback_files: Attachment[]
}

const emptyDraft = () => ({
  class_public_id: '', title: '', description: '', instructions: '', max_score: '10.00',
  open_at: '', due_at: '', allow_late: false, allow_resubmit: true
})
const draft = ref(emptyDraft())
const essays = ref<Array<{ essay: Essay; prompt_files: Attachment[] }>>([])
const classes = ref<ClassItem[]>([])
const promptFiles = ref<File[]>([])
const feedbackFiles = ref<File[]>([])
const showDraft = ref(false)
const activeEssay = ref<string | null>(null)
const submissions = ref<Submission[]>([])
const grading = ref<Submission | null>(null)
const grade = ref({ score: '', feedback: '' })
const busy = ref(false)
const error = ref('')
const message = ref('')
const statuses: Record<Essay['status'], string> = {
  DRAFT: 'Bản nháp', PUBLISHED: 'Đã công bố', CLOSED: 'Đã đóng'
}
const route = useRoute()
const classId = typeof route.query.class === 'string' ? route.query.class : ''

function reportError(cause: unknown) {
  error.value = cause instanceof Error ? cause.message : 'Không thể thực hiện thao tác.'
}

async function loadEssays() {
  const query = classId ? `?class_public_id=${encodeURIComponent(classId)}` : ''
  essays.value = await apiRequest(`/api/v1/essay-assessments${query}`)
}

onMounted(async () => {
  try {
    const [, rows] = await Promise.all([loadEssays(), apiRequest<ClassItem[]>('/api/v1/classes')])
    classes.value = rows.filter(row => row.status === 'ACTIVE' && ['OWNER', 'TEACHER', 'ASSISTANT'].includes(row.member_role))
    if (classes.value.some(row => row.public_id === classId)) {
      draft.value.class_public_id = classId
      showDraft.value = route.query.create === '1'
    }
    const selectedEssay = route.query.essay
    if (typeof selectedEssay === 'string' && essays.value.some(item => item.essay.public_id === selectedEssay)) {
      await showSubmissions(selectedEssay)
      await nextTick()
      document.getElementById(`essay-${selectedEssay}`)?.focus()
    }
  } catch (cause) {
    reportError(cause)
  }
})

function uploadBody(data: unknown, files: File[]) {
  const form = new FormData()
  if (files.length > 5) throw new Error('Chọn tối đa 5 tệp.')
  form.set('data', JSON.stringify(data))
  for (const file of files) form.append('file', file)
  return form
}

async function createDraft() {
  if (busy.value) return
  busy.value = true
  error.value = ''
  try {
    await apiUpload('/api/v1/essay-assessments', uploadBody({
      ...draft.value, max_score: String(draft.value.max_score),
      open_at: new Date(draft.value.open_at).toISOString(),
      due_at: new Date(draft.value.due_at).toISOString()
    }, promptFiles.value))
    showDraft.value = false
    draft.value = { ...emptyDraft(), class_public_id: classes.value.some(row => row.public_id === classId) ? classId : '' }
    promptFiles.value = []
    message.value = 'Đã lưu bài tự luận ở trạng thái nháp.'
    await loadEssays()
  } catch (cause) {
    reportError(cause)
  } finally {
    busy.value = false
  }
}

async function changeStatus(essay: Essay, status: 'PUBLISHED' | 'CLOSED') {
  if (busy.value) return
  busy.value = true
  error.value = ''
  try {
    await apiRequest(`/api/v1/essay-assessments/${essay.public_id}/status`, {
      method: 'POST', body: JSON.stringify({ status })
    })
    message.value = status === 'PUBLISHED' ? 'Đã công bố bài tự luận.' : 'Đã đóng bài tự luận.'
    await loadEssays()
  } catch (cause) {
    reportError(cause)
  } finally {
    busy.value = false
  }
}

async function showSubmissions(essayId: string) {
  activeEssay.value = essayId
  grading.value = null
  submissions.value = []
  try {
    const rows = await apiRequest<Submission[]>(`/api/v1/assignment-publications/${essayId}/submissions`)
    if (activeEssay.value === essayId) submissions.value = rows
  } catch (cause) {
    reportError(cause)
  }
}

function startGrade(submission: Submission) {
  grading.value = submission
  grade.value = { score: submission.draft_score ?? submission.score ?? '', feedback: submission.draft_feedback ?? '' }
  feedbackFiles.value = []
  error.value = ''
}

async function saveDraftGrade() {
  const current = grading.value
  const essayId = activeEssay.value
  if (!current || !essayId || busy.value) return
  busy.value = true
  error.value = ''
  try {
    await apiUpload(`/api/v1/essay-submissions/${current.public_id}/draft-grade`, uploadBody({
      ...grade.value, score: String(grade.value.score),
      expected_version: Math.max(0, ...current.submitted_files.map(file => file.version))
    }, feedbackFiles.value))
    message.value = 'Đã lưu điểm nháp.'
    await showSubmissions(essayId)
  } catch (cause) {
    reportError(cause)
  } finally {
    busy.value = false
  }
}

async function publishGrade(submission: Submission) {
  const essayId = activeEssay.value
  if (!essayId || busy.value) return
  busy.value = true
  error.value = ''
  try {
    await apiRequest(`/api/v1/essay-submissions/${submission.public_id}/publish-grade`, { method: 'POST' })
    message.value = 'Đã công bố điểm và phản hồi cho học sinh.'
    await showSubmissions(essayId)
  } catch (cause) {
    reportError(cause)
  } finally {
    busy.value = false
  }
}
</script>

<template>
  <AppShell section="teacher">
    <div class="space-y-5">
      <header class="flex flex-wrap items-center justify-between gap-3">
        <h1 class="text-2xl font-bold text-slate-900">Kiểm tra tự luận</h1>
        <button type="button" class="min-h-[44px] rounded-lg bg-blue-700 px-4 text-sm font-semibold text-white"
          :aria-expanded="showDraft" @click="showDraft = !showDraft">{{ showDraft ? 'Đóng biểu mẫu' : 'Tạo bài tự luận' }}</button>
      </header>
      <p v-if="error" role="alert" class="rounded-lg bg-red-50 p-3 text-sm text-red-800">{{ error }}</p>
      <p v-if="message" role="status" class="rounded-lg bg-emerald-50 p-3 text-sm text-emerald-800">{{ message }}</p>
      <form v-if="showDraft" class="grid gap-3 rounded-xl border bg-white p-4 sm:grid-cols-2" @submit.prevent="createDraft">
        <label class="grid gap-1 text-sm">Lớp học
          <select v-model="draft.class_public_id" required class="min-h-[44px] rounded-lg border px-3">
            <option value="">Chọn lớp</option>
            <option v-for="classroom in classes" :key="classroom.public_id" :value="classroom.public_id">{{ classroom.name }}</option>
          </select>
        </label>
        <label class="grid gap-1 text-sm">Tiêu đề <input v-model="draft.title" type="text" required minlength="3" maxlength="200" class="min-h-[44px] rounded-lg border px-3" /></label>
        <label class="grid gap-1 text-sm">Giờ mở <input v-model="draft.open_at" type="datetime-local" required class="min-h-[44px] min-w-0 rounded-lg border px-2" /></label>
        <label class="grid gap-1 text-sm">Hạn nộp <input v-model="draft.due_at" type="datetime-local" required class="min-h-[44px] min-w-0 rounded-lg border px-2" /></label>
        <label class="grid gap-1 text-sm">Điểm tối đa <input v-model="draft.max_score" type="number" required min="0.01" max="100" step="0.01" class="min-h-[44px] rounded-lg border px-3" /></label>
        <label class="grid gap-1 text-sm">Tệp đề bài
          <input type="file" multiple required accept=".pdf,.docx,.jpg,.jpeg,.png" class="min-h-[44px] w-full rounded-lg border p-2 text-xs"
            @change="promptFiles = Array.from(($event.target as HTMLInputElement).files ?? [])" />
        </label>
        <label class="grid gap-1 text-sm">Mô tả <textarea v-model="draft.description" rows="2" class="rounded-lg border p-2" /></label>
        <label class="grid gap-1 text-sm">Hướng dẫn làm bài <textarea v-model="draft.instructions" rows="2" class="rounded-lg border p-2" /></label>
        <label class="flex min-h-[44px] items-center gap-2 text-sm"><input v-model="draft.allow_late" type="checkbox" /> Cho phép nộp muộn</label>
        <label class="flex min-h-[44px] items-center gap-2 text-sm"><input v-model="draft.allow_resubmit" type="checkbox" /> Cho phép nộp lại</label>
        <button type="submit" :disabled="busy" class="min-h-[44px] justify-self-start rounded-lg bg-blue-700 px-4 text-sm text-white">Lưu nháp đề</button>
      </form>
      <p v-if="!essays.length && !error" class="text-sm text-slate-600">Chưa có bài tự luận.</p>
      <RouterLink v-if="classId && classes.some(row => row.public_id === classId)" :to="{ path: `/teacher/classes/${encodeURIComponent(classId)}`, query: { tab: 'quizzes' } }" class="inline-flex min-h-[44px] items-center text-sm font-semibold text-blue-700">Về bài kiểm tra của lớp</RouterLink>
      <article v-for="{ essay, prompt_files } in essays" :id="`essay-${essay.public_id}`" :key="essay.public_id" tabindex="-1" class="scroll-mt-20 space-y-3 rounded-xl border bg-white p-4">
        <h2 class="font-bold">{{ essay.title }}</h2>
        <p class="text-sm text-slate-600">{{ essay.class_name }} · {{ statuses[essay.status] }} · {{ essay.max_score }} điểm</p>
        <div class="flex flex-wrap gap-2 text-sm">
          <a v-for="file in prompt_files" :key="file.index" :href="`/api/v1/essay-assessments/${essay.public_id}/files/${file.index}`" class="break-all text-blue-700 underline">{{ file.name }}</a>
        </div>
        <div class="flex flex-wrap gap-2 text-sm">
          <button v-if="essay.can_manage && essay.status === 'DRAFT'" type="button" :disabled="busy" class="min-h-[44px] rounded-lg border px-3" @click="changeStatus(essay, 'PUBLISHED')">Công bố đề</button>
          <button v-if="essay.can_manage && essay.status === 'PUBLISHED'" type="button" :disabled="busy" class="min-h-[44px] rounded-lg border px-3" @click="changeStatus(essay, 'CLOSED')">Đóng bài</button>
          <button v-if="essay.status !== 'DRAFT'" type="button" class="min-h-[44px] rounded-lg border px-3" @click="showSubmissions(essay.public_id)">Xem bài nộp</button>
        </div>
        <div v-if="activeEssay === essay.public_id" class="space-y-3 border-t pt-3">
          <p v-if="!submissions.length" class="text-sm text-slate-600">Chưa có bài nộp.</p>
          <div v-for="submission in submissions" :key="submission.public_id" class="space-y-2 border-b pb-3 text-sm">
            <h3 class="font-semibold">{{ submission.student_name }}</h3>
            <p v-if="submission.score !== null">Điểm đã công bố {{ submission.score }}</p>
            <p v-if="submission.draft_score !== null">Điểm nháp {{ submission.draft_score }}</p>
            <ul class="space-y-1">
              <li v-for="file in submission.submitted_files" :key="file.public_id">
                <a :href="`/api/v1/submission-files/${file.public_id}/download`" class="break-all text-blue-700 underline">{{ file.filename }}</a>
              </li>
              <li v-for="file in submission.feedback_files" :key="file.index">
                <a :href="`/api/v1/essay-submissions/${submission.public_id}/feedback/${file.index}`" class="break-all text-blue-700 underline">Phản hồi {{ file.name }}</a>
              </li>
            </ul>
            <div class="flex flex-wrap gap-2">
              <button type="button" class="min-h-[44px] rounded-lg border px-3" @click="startGrade(submission)">Chấm bài</button>
              <button v-if="submission.draft_score !== null" type="button" :disabled="busy" class="min-h-[44px] rounded-lg border px-3" @click="publishGrade(submission)">Công bố điểm</button>
            </div>
            <form v-if="grading?.public_id === submission.public_id" class="grid gap-3 sm:grid-cols-2" @submit.prevent="saveDraftGrade">
              <label class="grid gap-1">Điểm <input v-model="grade.score" type="number" min="0" :max="Number(essay.max_score)" step="0.01" required class="min-h-[44px] rounded-lg border px-3" /></label>
              <label class="grid gap-1">Tệp phản hồi
                <input type="file" multiple accept=".pdf,.docx,.jpg,.jpeg,.png" class="min-h-[44px] w-full rounded-lg border p-2"
                  @change="feedbackFiles = Array.from(($event.target as HTMLInputElement).files ?? [])" />
              </label>
              <label class="grid gap-1 sm:col-span-2">Nhận xét <textarea v-model="grade.feedback" rows="2" maxlength="20000" class="rounded-lg border p-2" /></label>
              <button type="submit" :disabled="busy" class="min-h-[44px] justify-self-start rounded-lg bg-blue-700 px-4 text-white">Lưu điểm nháp</button>
            </form>
          </div>
        </div>
      </article>
    </div>
  </AppShell>
</template>

<script setup lang="ts">
import { nextTick, onMounted, ref, watch } from 'vue'
import { useRoute } from 'vue-router'
import AppShell from '../components/AppShell.vue'
import type { ClassHomework } from '../components/ClassAssignments.vue'
import { apiRequest, type ClassItem } from '../services/api'
import { uploadTeacherFiles, type TeacherUpload } from '../services/teacherUploads'

interface Assignment {
  public_id: string
  title: string
  description: string | null
  max_score: string
  submission_type: string
  assignment_type: string
  can_manage?: boolean
}

interface Publication {
  public_id: string
  class_name: string
  due_at: string | null
  assignment_scope: 'all' | 'selected'
}

interface Member {
  user_public_id: string
  name: string
  role: string
  status: string
}

interface Submission {
  public_id: string
  student_name: string
  content: string | null
  status: string
  score: string | null
  feedback: string | null
  submitted_files: Array<{ public_id: string; filename: string; version: number }>
}

const assignments = ref<Assignment[]>([])
const route = useRoute()
const classId = typeof route.query.class === 'string' ? route.query.class : ''
const classes = ref<ClassItem[]>([])
const form = ref({ title: '', topic: '', max_score: '10.00', description: '', submission_type: 'BOTH' })
const uploads = ref<TeacherUpload[]>([])
const error = ref<string | null>(null)
const status = ref('')
const showCreate = ref(false)
const editing = ref<string | null>(null)
const draft = ref({ title: '', description: '', max_score: '10.00' })
const loading = ref(true)
const saving = ref(false)
const publishDialog = ref<HTMLDialogElement>()
const publishing = ref<Assignment | null>(null)
const publishError = ref('')
const members = ref<Member[]>([])
const membersLoading = ref(false)
const delivery = ref({
  class_public_id: '', due_at: '', allow_late: true, allow_resubmit: true,
  assignment_scope: 'all', student_public_ids: [] as string[]
})
const activeAssignment = ref<string | null>(null)
const publications = ref<Publication[]>([])
const activePublication = ref<string | null>(null)
const submissions = ref<Submission[]>([])
const grading = ref<Submission | null>(null)
const grade = ref({ score: '', feedback: '' })

async function load() {
  assignments.value = (await apiRequest<Assignment[]>('/api/v1/assignments'))
    .filter((item) => item.assignment_type === 'HOMEWORK')
}

onMounted(async () => {
  try {
    const [, owned] = await Promise.all([load(), apiRequest<ClassItem[]>('/api/v1/classes')])
    classes.value = owned.filter((item) => item.status === 'ACTIVE' && ['OWNER', 'TEACHER', 'ASSISTANT'].includes(item.member_role))
    if (route.query.create === '1' && classes.value.some(item => item.public_id === classId)) {
      showCreate.value = true
    }
    if (classId && typeof route.query.publication === 'string') {
      const rows = await apiRequest<ClassHomework[]>(`/api/v1/classes/${encodeURIComponent(classId)}/assignments`)
      const item = rows.find(row => row.public_id === route.query.publication)
      if (item) {
        const owned = assignments.value.find(row => row.public_id === item.assignment_public_id)
        if (!owned) assignments.value.unshift({ ...item, public_id: item.assignment_public_id, assignment_type: 'HOMEWORK' })
        activeAssignment.value = item.assignment_public_id
        publications.value = [item]
        await showSubmissions(item.public_id)
        loading.value = false
        await nextTick()
        document.getElementById(`assignment-${item.assignment_public_id}`)?.focus()
      } else {
        error.value = 'Không tìm thấy bài tập đã giao trong lớp.'
      }
    }
  } catch (e) {
    error.value = e instanceof Error ? e.message : 'Không thể tải danh sách bài tập.'
  } finally {
    loading.value = false
  }
})

watch(() => [delivery.value.class_public_id, delivery.value.assignment_scope], async ([classId, scope], _, onCleanup) => {
  members.value = []
  delivery.value.student_public_ids = []
  if (!classId || scope !== 'selected') {
    membersLoading.value = false
    return
  }
  const controller = new AbortController()
  onCleanup(() => controller.abort())
  membersLoading.value = true
  publishError.value = ''
  try {
    const rows = await apiRequest<Member[]>(`/api/v1/classes/${encodeURIComponent(classId)}/members`, { signal: controller.signal })
    if (!controller.signal.aborted) members.value = rows.filter((item) => item.role === 'STUDENT' && item.status === 'ACTIVE')
  } catch (e) {
    if (!controller.signal.aborted) publishError.value = e instanceof Error ? e.message : 'Không thể tải học sinh trong lớp.'
  } finally {
    if (!controller.signal.aborted) membersLoading.value = false
  }
})

async function createAssignment() {
  error.value = null
  saving.value = true
  try {
    const file_public_ids = await uploadTeacherFiles(uploads.value, 'ASSIGNMENT')
    await apiRequest('/api/v1/assignments', {
      method: 'POST',
      body: JSON.stringify({ ...form.value, max_score: String(form.value.max_score), file_public_ids })
    })
    form.value = { title: '', topic: '', max_score: '10.00', description: '', submission_type: 'BOTH' }
    uploads.value = []
    showCreate.value = false
    status.value = 'Tạo bài tập mới thành công.'
    await load()
  } catch (e: unknown) {
    error.value = e instanceof Error ? e.message : 'Lỗi tạo bài tập.'
  } finally {
    saving.value = false
  }
}

function startEdit(assignment: Assignment) {
  editing.value = assignment.public_id
  draft.value = {
    title: assignment.title,
    description: assignment.description ?? '',
    max_score: assignment.max_score
  }
  error.value = null
  status.value = ''
}

async function saveDraft() {
  if (!editing.value || saving.value) return
  saving.value = true
  error.value = null
  try {
    const updated = await apiRequest<Assignment>(`/api/v1/assignments/${encodeURIComponent(editing.value)}`, {
      method: 'PATCH',
      body: JSON.stringify({ ...draft.value, max_score: String(draft.value.max_score) })
    })
    assignments.value = assignments.value.map(assignment => assignment.public_id === updated.public_id ? updated : assignment)
    editing.value = null
    status.value = 'Đã cập nhật bài tập.'
  } catch (e) {
    error.value = e instanceof Error ? e.message : 'Không thể cập nhật bài tập.'
  } finally {
    saving.value = false
  }
}

async function removeAssignment(pub: string) {
  error.value = null
  try {
    await apiRequest(`/api/v1/assignments/${encodeURIComponent(pub)}`, { method: 'DELETE' })
    await load()
  } catch (e) {
    error.value = e instanceof Error ? e.message : 'Không thể xóa bài tập.'
  }
}

function openPublish(assignment: Assignment) {
  publishing.value = assignment
  publishError.value = ''
  delivery.value = {
    class_public_id: classes.value.some(item => item.public_id === classId) ? classId : '',
    due_at: '', allow_late: true, allow_resubmit: true, assignment_scope: 'all', student_public_ids: [],
  }
  publishDialog.value?.showModal()
}

async function publishAssignment() {
  if (!publishing.value || saving.value) return
  const assignmentId = publishing.value.public_id
  saving.value = true
  publishError.value = ''
  try {
    await apiRequest(`/api/v1/assignments/${encodeURIComponent(assignmentId)}/publications`, {
      method: 'POST',
      body: JSON.stringify({
        ...delivery.value,
        due_at: delivery.value.due_at ? new Date(delivery.value.due_at).toISOString() : null
      })
    })
    publishDialog.value?.close()
    status.value = 'Giao bài tập cho lớp thành công.'
    await showPublications(assignmentId)
  } catch (e) {
    publishError.value = e instanceof Error ? e.message : 'Không thể giao bài tập.'
  } finally {
    saving.value = false
  }
}

async function showPublications(assignmentId: string) {
  activeAssignment.value = assignmentId
  publications.value = []
  activePublication.value = null
  grading.value = null
  error.value = null
  try {
    const rows = await apiRequest<Publication[]>(`/api/v1/assignments/${encodeURIComponent(assignmentId)}/publications`)
    if (activeAssignment.value === assignmentId) publications.value = rows
  } catch (e) {
    error.value = e instanceof Error ? e.message : 'Không thể tải các lớp được giao bài.'
  }
}

async function showSubmissions(publicationId: string) {
  activePublication.value = publicationId
  submissions.value = []
  grading.value = null
  error.value = null
  try {
    const rows = await apiRequest<Submission[]>(`/api/v1/assignment-publications/${encodeURIComponent(publicationId)}/submissions`)
    if (activePublication.value === publicationId) submissions.value = rows
  } catch (e) {
    error.value = e instanceof Error ? e.message : 'Không thể tải danh sách bài nộp.'
  }
}

function startGrade(submission: Submission, maxScore: string) {
  grading.value = submission
  grade.value = { score: submission.score ?? maxScore, feedback: submission.feedback ?? '' }
}

async function saveGrade() {
  if (!grading.value || !activePublication.value || saving.value) return
  const publicationId = activePublication.value
  saving.value = true
  error.value = null
  try {
    const normalizedScore = String(grade.value.score).trim().replace(',', '.')
    await apiRequest(`/api/v1/submissions/${encodeURIComponent(grading.value.public_id)}/grade`, {
      method: 'POST', body: JSON.stringify({ ...grade.value, score: normalizedScore, publish: true })
    })
    status.value = 'Đã lưu điểm bài nộp.'
    await showSubmissions(publicationId)
  } catch (e) {
    error.value = e instanceof Error ? e.message : 'Không thể lưu điểm.'
  } finally {
    saving.value = false
  }
}

async function retractSubmission(submissionId: string, publicationId: string) {
  if (saving.value || !window.confirm('Gỡ bài nộp này để học sinh có thể nộp lại?')) return
  saving.value = true
  error.value = null
  try {
    await apiRequest(`/api/v1/submissions/${encodeURIComponent(submissionId)}/retract`, { method: 'POST', body: '{}' })
    status.value = 'Đã gỡ bài nộp của học sinh.'
    await showSubmissions(publicationId)
  } catch (e) {
    error.value = e instanceof Error ? e.message : 'Không thể gỡ bài nộp.'
  } finally {
    saving.value = false
  }
}
</script>

<template>
  <AppShell section="teacher">
    <div class="space-y-6">
      <header class="flex flex-wrap items-center justify-between gap-3">
        <h1 class="text-2xl font-extrabold text-slate-900">Danh mục Bài tập tự luận &amp; Dự án</h1>
        <router-link to="/teacher/essay-assessments" class="inline-flex min-h-[44px] items-center rounded-xl border px-4 text-sm font-semibold text-blue-700">Kiểm tra tự luận</router-link>
        <button type="button" class="min-h-[44px] rounded-xl bg-blue-600 px-5 text-sm font-semibold text-white" :aria-expanded="showCreate" @click="showCreate = !showCreate">
          {{ showCreate ? 'Đóng biểu mẫu' : '+ Tạo bài tập mới' }}
        </button>
      </header>
      <p v-if="status" role="status" class="rounded-xl bg-emerald-50 p-3 text-sm text-emerald-800">{{ status }}</p>
      <div v-if="error" role="alert" class="rounded-xl border border-red-200 bg-red-50 p-3 text-sm text-red-700">{{ error }}</div>

      <form v-if="showCreate" class="grid grid-cols-1 gap-3 rounded-2xl border border-slate-200 bg-white p-5 sm:grid-cols-2" @submit.prevent="createAssignment">
        <input v-model="form.title" aria-label="Tiêu đề bài tập" type="text" required maxlength="200" placeholder="Tiêu đề bài tập..." class="min-h-[44px] rounded-xl border border-slate-300 px-3 text-sm" />
        <input v-model="form.topic" aria-label="Chuyên đề" type="text" placeholder="Chuyên đề..." class="min-h-[44px] rounded-xl border border-slate-300 px-3 text-sm" />
        <input v-model="form.max_score" aria-label="Điểm tối đa" type="number" min="1" max="100" step="0.01" required class="min-h-[44px] rounded-xl border border-slate-300 px-3 text-sm" />
        <select v-model="form.submission_type" aria-label="Hình thức nộp" class="min-h-[44px] rounded-xl border border-slate-300 px-3 text-sm">
          <option value="BOTH">Văn bản &amp; Tệp đính kèm</option>
          <option value="TEXT">Chỉ văn bản</option>
          <option value="FILE">Chỉ tệp đính kèm</option>
        </select>
        <textarea v-model="form.description" aria-label="Hướng dẫn làm bài" rows="2" placeholder="Hướng dẫn làm bài..." class="sm:col-span-2 rounded-xl border border-slate-300 p-3 text-sm" />
        <label class="grid gap-1 text-sm sm:col-span-2">Tệp đề bài
          <input type="file" multiple :disabled="saving" class="min-h-[44px] rounded-xl border border-slate-300 px-3 py-2" @change="uploads = Array.from(($event.target as HTMLInputElement).files ?? [], file => ({ file }))">
        </label>
        <div class="sm:col-span-2 flex justify-end">
          <button type="submit" :disabled="saving" class="min-h-[44px] rounded-xl bg-blue-600 px-5 text-sm font-semibold text-white">Tạo bài tập</button>
        </div>
      </form>

      <p v-if="loading" role="status">Đang tải bài tập…</p>
      <p v-else-if="!assignments.length && !error">Chưa có bài tập nào.</p>
      <div v-else class="space-y-4">
        <article v-for="a in assignments" :id="`assignment-${a.public_id}`" :key="a.public_id" tabindex="-1" class="scroll-mt-20 space-y-3 rounded-2xl border border-slate-200 bg-white p-5 shadow-sm">
          <div>
            <h2 class="font-bold text-slate-900">{{ a.title }}</h2>
            <p class="mt-1 text-xs text-slate-500">Điểm tối đa: {{ a.max_score }} · {{ a.submission_type }}</p>
            <p v-if="a.description" class="mt-2 text-xs text-slate-600">{{ a.description }}</p>
          </div>
          <div v-if="a.can_manage !== false" class="flex flex-wrap gap-2">
            <button type="button" class="min-h-[44px] rounded-lg bg-blue-50 px-3 text-sm font-semibold text-blue-700" @click="openPublish(a)">Giao cho Lớp →</button>
            <button type="button" class="min-h-[44px] rounded-lg border px-3 text-sm" @click="startEdit(a)">Sửa bài tập</button>
            <button type="button" class="min-h-[44px] rounded-lg border px-3 text-sm" @click="showPublications(a.public_id)">Lớp đã giao và bài nộp</button>
            <button type="button" class="min-h-[44px] px-3 text-sm font-semibold text-red-600" @click="removeAssignment(a.public_id)">Xóa</button>
          </div>
          <form v-if="editing === a.public_id" class="grid gap-3 border-t pt-3 sm:grid-cols-2" @submit.prevent="saveDraft">
            <label class="grid gap-1 text-sm">
              Tiêu đề bài tập
              <input v-model="draft.title" type="text" required minlength="3" maxlength="200" class="min-h-[44px] rounded-lg border px-3" />
            </label>
            <label class="grid gap-1 text-sm">
              Điểm tối đa
              <input v-model="draft.max_score" type="number" required min="1" max="100" step="0.01" class="min-h-[44px] rounded-lg border px-3" />
            </label>
            <label class="grid gap-1 text-sm sm:col-span-2">
              Hướng dẫn làm bài
              <textarea v-model="draft.description" rows="3" maxlength="20000" class="rounded-lg border p-2" />
            </label>
            <div class="flex flex-wrap gap-2 sm:col-span-2">
              <button type="button" :disabled="saving" class="min-h-[44px] rounded-lg border px-3" @click="editing = null">Hủy</button>
              <button type="submit" :disabled="saving" class="min-h-[44px] rounded-lg bg-blue-600 px-3 font-semibold text-white">Lưu bài tập</button>
            </div>
          </form>
          <section v-if="activeAssignment === a.public_id" class="space-y-3 border-t pt-3">
            <p v-if="!publications.length" class="text-sm text-slate-600">Chưa có lớp được giao.</p>
            <div v-for="publication in publications" :key="publication.public_id" class="space-y-2 rounded-lg border p-3">
              <button type="button" class="min-h-[44px] text-left font-semibold text-blue-700" @click="showSubmissions(publication.public_id)">{{ publication.class_name }} · Xem bài nộp</button>
              <div v-if="activePublication === publication.public_id" class="space-y-3">
                <p v-if="!submissions.length" class="text-sm text-slate-600">Chưa có bài nộp.</p>
                <div v-for="submission in submissions" :key="submission.public_id" class="space-y-2 border-t pt-3 text-sm">
                  <p class="font-semibold">{{ submission.student_name }} <span v-if="submission.score !== null">· {{ submission.score }} điểm</span></p>
                  <p class="whitespace-pre-wrap break-words">{{ submission.content }}</p>
                  <ul v-if="submission.submitted_files.length" class="space-y-1">
                    <li v-for="file in submission.submitted_files" :key="file.public_id">
                      <a :href="`/api/v1/submission-files/${file.public_id}/download`" class="break-all text-blue-700 underline">{{ file.filename }}</a>
                    </li>
                  </ul>
                  <div class="flex flex-wrap items-center gap-3">
                    <button type="button" class="min-h-[44px] font-semibold text-blue-700" @click="startGrade(submission, a.max_score)">Chấm bài</button>
                    <button v-if="submission.score === null && submission.status !== 'GRADED'" type="button" :disabled="saving" class="min-h-[44px] font-semibold text-red-700" @click="retractSubmission(submission.public_id, publication.public_id)">Gỡ bài nộp</button>
                  </div>
                  <form v-if="grading?.public_id === submission.public_id" class="space-y-2" @submit.prevent="saveGrade">
                    <label class="block">Điểm <input v-model="grade.score" required type="text" inputmode="decimal" placeholder="VD: 8.5 hoặc 8,5" class="min-h-[44px] rounded-lg border px-2" /></label>
                    <label class="block">Nhận xét <textarea v-model="grade.feedback" maxlength="2000" class="block w-full rounded-lg border p-2" /></label>
                    <button type="submit" :disabled="saving" class="min-h-[44px] rounded-lg bg-blue-600 px-3 font-semibold text-white">Lưu điểm</button>
                  </form>
                </div>
              </div>
            </div>
          </section>
        </article>
      </div>

      <dialog ref="publishDialog" aria-labelledby="publish-title" class="w-[calc(100%-2rem)] max-w-lg rounded-2xl p-5 shadow-xl backdrop:bg-slate-900/50">
        <form class="space-y-4" @submit.prevent="publishAssignment">
          <h2 id="publish-title" class="text-lg font-bold">Giao bài cho lớp</h2>
          <p v-if="publishing" class="text-sm text-slate-600">{{ publishing.title }}</p>
          <p v-if="publishError" role="alert" class="text-sm text-red-700">{{ publishError }}</p>
          <label class="block text-sm font-semibold">Chọn lớp học
            <select v-model="delivery.class_public_id" required class="mt-1 block min-h-[44px] w-full rounded-lg border px-3">
              <option disabled value="">Chọn lớp học</option>
              <option v-for="item in classes" :key="item.public_id" :value="item.public_id">{{ item.name }}</option>
            </select>
          </label>
          <label class="block text-sm font-semibold">Hạn nộp bài
            <input v-model="delivery.due_at" type="datetime-local" class="mt-1 block min-h-[44px] w-full rounded-lg border px-3" />
          </label>
          <label class="flex min-h-[44px] items-center gap-2 text-sm"><input v-model="delivery.allow_late" type="checkbox" /> Cho phép nộp muộn sau hạn</label>
          <label class="flex min-h-[44px] items-center gap-2 text-sm"><input v-model="delivery.allow_resubmit" type="checkbox" /> Cho phép học sinh nộp lại</label>
          <label class="block text-sm font-semibold">Phạm vi giao bài
            <select v-model="delivery.assignment_scope" class="mt-1 block min-h-[44px] w-full rounded-lg border px-3">
              <option value="all">Cả lớp</option>
              <option value="selected">Học sinh được chọn</option>
            </select>
          </label>
          <fieldset v-if="delivery.assignment_scope === 'selected' && delivery.class_public_id" class="max-h-40 overflow-y-auto rounded-lg border px-3">
            <legend class="text-sm font-semibold">Học sinh nhận bài</legend>
            <p v-if="membersLoading" role="status">Đang tải học sinh…</p>
            <p v-else-if="!members.length" class="py-2 text-sm">Chưa có học sinh đang học.</p>
            <label v-for="student in members" :key="student.user_public_id" class="flex min-h-[44px] items-center gap-2 text-sm">
              <input v-model="delivery.student_public_ids" :value="student.user_public_id" type="checkbox" /> {{ student.name }}
            </label>
          </fieldset>
          <div class="flex flex-wrap justify-end gap-2">
            <button type="button" class="min-h-[44px] rounded-lg border px-3" :disabled="saving" @click="publishDialog?.close()">Hủy</button>
            <button type="submit" class="min-h-[44px] rounded-lg bg-blue-600 px-4 font-semibold text-white disabled:opacity-50"
              :disabled="saving || !delivery.class_public_id || (delivery.assignment_scope === 'selected' && !delivery.student_public_ids.length)">Xác nhận giao bài</button>
          </div>
        </form>
      </dialog>
    </div>
  </AppShell>
</template>

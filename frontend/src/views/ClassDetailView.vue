<script setup lang="ts">
import { computed, nextTick, onMounted, onUnmounted, ref, watch } from 'vue'
import { useRoute, useRouter } from 'vue-router'
import AppShell from '../components/AppShell.vue'
import ClassAssignments from '../components/ClassAssignments.vue'
import ClassCommentPeriod from '../components/ClassCommentPeriod.vue'
import ClassCoverEditor from '../components/ClassCoverEditor.vue'
import ClassFeed from '../components/ClassFeed.vue'
import ClassGradebook from '../components/ClassGradebook.vue'
import ClassInvitationPanel from '../components/ClassInvitationPanel.vue'
import ClassMaterials from '../components/ClassMaterials.vue'
import ClassQuickQuiz from '../components/ClassQuickQuiz.vue'
import ClassQuizOverride from '../components/ClassQuizOverride.vue'
import ClassRoadmap, { type RoadmapPhase } from '../components/ClassRoadmap.vue'
import ClassSchedulePanel from '../components/ClassSchedulePanel.vue'
import ClassStudentResults from '../components/ClassStudentResults.vue'
import ClassTeachingStaff from '../components/ClassTeachingStaff.vue'
import { useAuthStore } from '../stores/auth'
import { apiRequest, type ClassItem } from '../services/api'

interface StudentComment {
  public_id: string
  student_public_id: string
  student_name: string
  period_type: string
  period_key: string
  title: string | null
  comment_date: string | null
  comment: string | null
  teacher_name: string
}

interface MemberItem {
  user_public_id: string
  name: string
  email?: string | null
  avatar_url?: string | null
  role: string
  status: string
  joined_at?: string | null
}

interface JoinReqItem {
  public_id: string
  user_name: string
  user_email: string | null
  status: string
  created_at?: string | null
}

interface QuizAssignItem {
  can_set_override: boolean
  public_id: string
  quiz_public_id: string
  quiz_title: string
  duration_minutes: number
  attempt_limit: number
  attempts_used: number
  open_at: string | null
  close_at: string | null
  status?: string
  is_quick_quiz?: boolean
  total_score?: string
  question_count?: number
  submitted_count?: number
  in_progress_count?: number
  avg_score?: string | null
  student_best_score?: string | null
  has_in_progress_attempt?: boolean
}

interface EssayItem {
  public_id: string
  title: string
  status: 'DRAFT' | 'PUBLISHED' | 'CLOSED'
  due_at: string | null
  open_at?: string | null
  max_score?: string
  can_manage?: boolean
  submitted_count?: number
  graded_count?: number
  my_submission_status?: string | null
  my_score?: string | null
}

const dateTimeFormat = new Intl.DateTimeFormat('vi-VN', { dateStyle: 'short', timeStyle: 'short' })
const shortDateFormat = new Intl.DateTimeFormat('vi-VN', { dateStyle: 'short' })

const route = useRoute()
const router = useRouter()
const auth = useAuthStore()
const classPublicId = String(route.params.publicId || '')

type SectionKey = 'feed' | 'lessons' | 'resources' | 'assignments' | 'quizzes' | 'roadmap' | 'comments' | 'manage' | 'gradebook' | 'results'
const validTabs = new Set<SectionKey>(['feed', 'lessons', 'resources', 'assignments', 'quizzes', 'roadmap', 'comments', 'manage', 'gradebook', 'results'])
const parseTab = (raw: unknown): SectionKey => (typeof raw === 'string' && validTabs.has(raw as SectionKey) ? (raw as SectionKey) : 'feed')

const isTeacher = computed(() => auth.user?.active_workspace_role === 'teacher')
const activeTab = ref<SectionKey>(parseTab(route.query.tab))
watch(() => route.query.tab, tab => {
  const next = parseTab(tab)
  if (next !== activeTab.value) activeTab.value = next
})

const classroom = ref<ClassItem | null>(null)
const phases = ref<RoadmapPhase[]>([])
const materialCounts = ref({ lessons: 0, resources: 0 })
const assignmentCount = ref(0)
const quizAssignments = ref<QuizAssignItem[]>([])
const essayTests = ref<EssayItem[]>([])
const examError = ref('')
const examLoading = ref(false)
const examSearch = ref('')
const examTypeFilter = ref<'ALL' | 'QUIZ' | 'ESSAY'>('ALL')
const examStatusFilter = ref<'ALL' | 'UPCOMING' | 'ACTIVE' | 'ENDED' | 'DRAFT'>('ALL')
const examBusy = ref(false)
const essayStatuses = { DRAFT: 'Bản nháp', PUBLISHED: 'Đã công bố', CLOSED: 'Đã đóng' }
const joinReqStatuses: Record<string, string> = { PENDING: 'Chờ duyệt', APPROVED: 'Đã duyệt', REJECTED: 'Đã từ chối' }
const comments = ref<StudentComment[]>([])
const members = ref<MemberItem[]>([])
const activeStudents = computed(() => members.value.filter(member => member.role === 'STUDENT' && member.status === 'ACTIVE'))
const joinRequests = ref<JoinReqItem[]>([])
const memberSearch = ref('')
const memberRole = ref('')
const activeMemberCount = computed(() => members.value.filter(member => member.status === 'ACTIVE').length)
const roles: Record<string, string> = { OWNER: 'Chủ lớp', TEACHER: 'Giáo viên', ASSISTANT: 'Trợ giảng', STUDENT: 'Học sinh' }
const searchText = (value: string) => value.trim().toLocaleLowerCase('vi').normalize('NFD').replace(/\p{Diacritic}/gu, '').replaceAll('đ', 'd')
const filteredMembers = computed(() => members.value.filter(member =>
  (!memberRole.value || member.role === memberRole.value) &&
  (searchText(member.name).includes(searchText(memberSearch.value)) || searchText(member.email ?? '').includes(searchText(memberSearch.value))),
))
const managing = ref(false)
const memberNotice = ref('')

const commentForm = ref({ student_public_id: '', comment: '', period_key: '', period_type: 'MONTHLY', comment_date: '', title: '' })
const commentError = ref('')
const commentNotice = ref('')
const commentBusy = ref(false)
const commentsLoading = ref(true)
const periodLabels: Record<string, string> = {
  WEEKLY: 'Hàng tuần', MONTHLY: 'Hàng tháng', MID_TERM: 'Giữa kỳ',
  END_TERM: 'Cuối kỳ', SEMESTER: 'Học kỳ', CUSTOM: 'Tùy chọn',
}
const error = ref<string | null>(null)
const loadError = ref('')
const editDialog = ref<HTMLDialogElement>()
const sectionsDialog = ref<HTMLDialogElement>()
const addContentDialog = ref<HTMLDialogElement>()
const classMaterials = ref<InstanceType<typeof ClassMaterials>>()
const quickQuiz = ref<InstanceType<typeof ClassQuickQuiz>>()
const quizNotice = ref('')
const coverRevision = ref(0)
const coverError = ref(false)
const editForm = ref({
  name: '', subject: '', grade: '', school_year: '', description: '',
  join_policy: 'REQUIRE_APPROVAL', allow_student_posts: true, public_roadmap: false,
})
const editError = ref('')
const savingClass = ref(false)
const archivingClass = ref(false)
const copied = ref('')
const classEndpoint = `/api/v1/classes/${encodeURIComponent(classPublicId)}`
const coverUrl = computed(() => `${classEndpoint}/cover?v=${coverRevision.value}`)
function classCoverChanged(hasCover: boolean) {
  if (classroom.value) classroom.value.has_cover = hasCover
  coverRevision.value++
  coverError.value = false
}
const teacherName = computed(() =>
  classroom.value?.owner_teacher_name
  ?? members.value.find(member => member.role === 'OWNER')?.name
  ?? (classroom.value?.member_role === 'OWNER' ? auth.user?.name : undefined))
const canUpdate = computed(() => isTeacher.value && ['OWNER', 'TEACHER', 'ASSISTANT'].includes(classroom.value?.member_role ?? ''))
const sections = computed(() => ([
  { key: 'feed' as const, title: 'Bảng tin' },
  { key: 'roadmap' as const, title: 'Lộ trình học', count: phases.value.length },
  { key: 'lessons' as const, title: 'Bài giảng', count: materialCounts.value.lessons },
  { key: 'resources' as const, title: 'Tài liệu', count: materialCounts.value.resources },
  { key: 'assignments' as const, title: 'Bài tập', count: assignmentCount.value },
  { key: 'quizzes' as const, title: 'Kiểm tra', count: quizAssignments.value.length + essayTests.value.length },
  { key: 'manage' as const, title: 'Thành viên', count: activeStudents.value.length, teacherOnly: true },
  { key: 'gradebook' as const, title: 'Bảng điểm', teacherOnly: true },
  { key: 'results' as const, title: 'Kết quả học tập', studentOnly: true },
  { key: 'comments' as const, title: 'Nhận xét' },
]).filter(section => (!('teacherOnly' in section) || isTeacher.value) && (!('studentOnly' in section) || !isTeacher.value)))

function quizLiveState(qa: QuizAssignItem): 'UPCOMING' | 'ACTIVE' | 'ENDED' {
  const now = Date.now()
  if (qa.open_at && Date.parse(qa.open_at) > now) return 'UPCOMING'
  if (qa.close_at && Date.parse(qa.close_at) < now) return 'ENDED'
  if (qa.status === 'CLOSED' || qa.status === 'ARCHIVED') return 'ENDED'
  return 'ACTIVE'
}

function essayLiveState(essay: EssayItem): 'DRAFT' | 'UPCOMING' | 'ACTIVE' | 'ENDED' {
  if (essay.status === 'DRAFT') return 'DRAFT'
  if (essay.status === 'CLOSED') return 'ENDED'
  const now = Date.now()
  if (essay.open_at && Date.parse(essay.open_at) > now) return 'UPCOMING'
  if (essay.due_at && Date.parse(essay.due_at) < now) return 'ENDED'
  return 'ACTIVE'
}

const liveStateMeta: Record<'DRAFT' | 'UPCOMING' | 'ACTIVE' | 'ENDED', { label: string; cls: string }> = {
  DRAFT: { label: 'Bản nháp', cls: 'bg-slate-100 text-slate-700' },
  UPCOMING: { label: 'Chưa mở', cls: 'bg-amber-100 text-amber-800' },
  ACTIVE: { label: '● Đang mở', cls: 'bg-emerald-100 text-emerald-800' },
  ENDED: { label: 'Đã đóng', cls: 'bg-slate-200 text-slate-700' },
}

const filteredQuizzes = computed(() => {
  if (examTypeFilter.value === 'ESSAY') return []
  const q = searchText(examSearch.value)
  return quizAssignments.value.filter(qa => {
    if (q && !searchText(qa.quiz_title).includes(q)) return false
    if (examStatusFilter.value !== 'ALL' && quizLiveState(qa) !== examStatusFilter.value) return false
    return true
  })
})

const filteredEssays = computed(() => {
  if (examTypeFilter.value === 'QUIZ') return []
  const q = searchText(examSearch.value)
  return essayTests.value.filter(e => {
    if (q && !searchText(e.title).includes(q)) return false
    if (examStatusFilter.value !== 'ALL' && essayLiveState(e) !== examStatusFilter.value) return false
    return true
  })
})

const totalSubmittedTests = computed(() =>
  quizAssignments.value.reduce((acc, q) => acc + (q.submitted_count ?? 0), 0) +
  essayTests.value.reduce((acc, e) => acc + (e.submitted_count ?? 0), 0),
)

function studentQuizCta(qa: QuizAssignItem) {
  const state = quizLiveState(qa)
  if (qa.has_in_progress_attempt && state !== 'ENDED') return { label: 'Tiếp tục làm bài →', enabled: true, cls: 'bg-amber-600 text-white hover:bg-amber-700' }
  if (state === 'UPCOMING') return { label: 'Chưa mở đề', enabled: false, cls: 'bg-slate-200 text-slate-600' }
  if (state === 'ENDED') return { label: 'Đã kết thúc', enabled: false, cls: 'bg-slate-200 text-slate-600' }
  if (qa.attempt_limit > 0 && qa.attempts_used >= qa.attempt_limit) return { label: 'Hết lượt làm bài', enabled: false, cls: 'bg-slate-200 text-slate-600' }
  return { label: 'Bắt đầu làm bài →', enabled: true, cls: 'bg-blue-600 text-white hover:bg-blue-700' }
}

let copyTimeout: ReturnType<typeof setTimeout>

async function copyClassCode() {
  if (!classroom.value) return
  clearTimeout(copyTimeout)
  try {
    await navigator.clipboard.writeText(classroom.value.class_code)
    copied.value = 'Đã chép'
  } catch {
    copied.value = 'Hãy chọn mã lớp để sao chép'
  }
  copyTimeout = setTimeout(() => { copied.value = '' }, 2500)
}

function selectSection(section: SectionKey) {
  activeTab.value = section
  sectionsDialog.value?.close()
  if (route.query.tab !== section) {
    void router.replace({ query: { ...route.query, tab: section } })
  }
  document.getElementById(`class-section-${section}`)?.scrollIntoView({ block: 'nearest', inline: 'nearest' })
}

async function addContent(section: 'roadmap' | 'lessons' | 'resources' | 'quizzes') {
  addContentDialog.value?.close()
  selectSection(section)
  await nextTick()
  if (section === 'roadmap') document.getElementById('roadmap-phase-title')?.focus()
  if (section === 'lessons') classMaterials.value?.createLesson()
  if (section === 'resources') classMaterials.value?.openUpload()
}

function openEdit() {
  const current = classroom.value
  if (!current) return
  editForm.value = {
    name: current.name, subject: current.subject ?? '', grade: current.grade ?? '',
    school_year: current.school_year ?? '', description: current.description ?? '',
    join_policy: current.join_policy ?? 'REQUIRE_APPROVAL',
    allow_student_posts: current.allow_student_posts ?? true,
    public_roadmap: current.public_roadmap ?? false,
  }
  editError.value = ''
  editDialog.value?.showModal()
}

async function saveClass() {
  if (savingClass.value) return
  savingClass.value = true
  editError.value = ''
  try {
    await apiRequest(classEndpoint, { method: 'PATCH', body: JSON.stringify(editForm.value) })
    classroom.value = await apiRequest<ClassItem>(classEndpoint)
    editDialog.value?.close()
  } catch (err) {
    editError.value = err instanceof Error ? err.message : 'Không thể cập nhật lớp học.'
  } finally {
    savingClass.value = false
  }
}

async function toggleArchiveClass() {
  if (!classroom.value || archivingClass.value) return
  const isArchived = classroom.value.status === 'ARCHIVED'
  if (!window.confirm(isArchived ? 'Khôi phục lớp học này sang trạng thái đang hoạt động?' : 'Tạm dừng (lưu trữ) lớp học này? Dữ liệu vẫn được giữ nguyên.')) return
  archivingClass.value = true
  editError.value = ''
  try {
    await apiRequest(`${classEndpoint}/${isArchived ? 'unarchive' : 'archive'}`, { method: 'POST', body: '{}' })
    classroom.value = await apiRequest<ClassItem>(classEndpoint)
    editDialog.value?.close()
  } catch (cause) {
    editError.value = cause instanceof Error ? cause.message : 'Không thể đổi trạng thái lớp học.'
  } finally {
    archivingClass.value = false
  }
}

async function loadAll() {
  loadError.value = ''
  try {
    if (!auth.loaded) await auth.fetchSession()
    classroom.value = await apiRequest<ClassItem>(classEndpoint)
  } catch (err) {
    loadError.value = err instanceof Error ? err.message : 'Không thể tải lớp học.'
    return
  }
  const [r] = await Promise.all([
    apiRequest<RoadmapPhase[]>(`/api/v1/classes/${encodeURIComponent(classPublicId)}/roadmap`).catch(() => []),
    loadAssessments(),
    loadComments(),
  ])
  phases.value = r

  if (isTeacher.value) {
    const [mem, reqs] = await Promise.all([
      apiRequest<MemberItem[]>(`/api/v1/classes/${encodeURIComponent(classPublicId)}/members`).catch(() => []),
      apiRequest<JoinReqItem[]>(`/api/v1/classes/${encodeURIComponent(classPublicId)}/join-requests`).catch(() => []),
    ])
    members.value = mem
    joinRequests.value = reqs
  }
}

onMounted(loadAll)
onUnmounted(() => clearTimeout(copyTimeout))

async function loadAssessments() {
  examLoading.value = true
  examError.value = ''
  const filter = `class_public_id=${encodeURIComponent(classPublicId)}`
  const [quizzes, essays] = await Promise.allSettled([
    apiRequest<QuizAssignItem[]>(`/api/v1/quiz-assignments?${filter}`),
    apiRequest<{ essay: EssayItem }[]>(`/api/v1/essay-assessments?${filter}`),
  ])
  if (quizzes.status === 'fulfilled') quizAssignments.value = quizzes.value
  if (essays.status === 'fulfilled') essayTests.value = essays.value.map(item => item.essay)
  if (quizzes.status === 'rejected' || essays.status === 'rejected') {
    examError.value = 'Không thể tải đầy đủ bài kiểm tra của lớp.'
  }
  examLoading.value = false
}

async function unassignQuiz(qa: QuizAssignItem) {
  if (examBusy.value || !window.confirm(`Gỡ bài kiểm tra “${qa.quiz_title}” khỏi lớp này?`)) return
  examBusy.value = true
  examError.value = ''
  quizNotice.value = ''
  try {
    const res = await apiRequest<{ archived: boolean }>(`/api/v1/quiz-assignments/${encodeURIComponent(qa.public_id)}`, { method: 'DELETE' })
    quizNotice.value = res.archived ? 'Đã lưu trữ bài kiểm tra (giữ nguyên kết quả học sinh).' : 'Đã gỡ bài kiểm tra khỏi lớp.'
    await loadAssessments()
  } catch (cause) {
    examError.value = cause instanceof Error ? cause.message : 'Không thể gỡ bài kiểm tra.'
  } finally {
    examBusy.value = false
  }
}

async function transitionEssay(essay: EssayItem, status: 'PUBLISHED' | 'CLOSED') {
  if (examBusy.value) return
  examBusy.value = true
  examError.value = ''
  quizNotice.value = ''
  try {
    await apiRequest(`/api/v1/essay-assessments/${encodeURIComponent(essay.public_id)}/status`, {
      method: 'POST', body: JSON.stringify({ status }),
    })
    quizNotice.value = status === 'PUBLISHED' ? 'Đã công bố bài tự luận.' : 'Đã đóng bài tự luận.'
    await loadAssessments()
  } catch (cause) {
    examError.value = cause instanceof Error ? cause.message : 'Không thể cập nhật trạng thái bài tự luận.'
  } finally {
    examBusy.value = false
  }
}

async function deleteEssay(essay: EssayItem) {
  if (examBusy.value || !window.confirm(`Xóa bài tự luận “${essay.title}”?`)) return
  examBusy.value = true
  examError.value = ''
  quizNotice.value = ''
  try {
    await apiRequest(`/api/v1/essay-assessments/${encodeURIComponent(essay.public_id)}`, { method: 'DELETE' })
    quizNotice.value = 'Đã xóa bài tự luận.'
    await loadAssessments()
  } catch (cause) {
    examError.value = cause instanceof Error ? cause.message : 'Không thể xóa bài tự luận.'
  } finally {
    examBusy.value = false
  }
}

async function loadComments() {
  commentsLoading.value = true
  commentError.value = ''
  try {
    comments.value = await apiRequest<StudentComment[]>(`${classEndpoint}/comments`, { cache: 'no-store' })
  } catch (cause) {
    commentError.value = cause instanceof Error ? cause.message : 'Không thể tải nhận xét.'
  } finally {
    commentsLoading.value = false
  }
}

function editComment(row: StudentComment) {
  commentError.value = ''
  commentNotice.value = ''
  commentForm.value = {
    student_public_id: row.student_public_id,
    period_key: row.period_key,
    period_type: row.period_type,
    title: row.title ?? '',
    comment_date: row.comment_date ?? '',
    comment: row.comment ?? '',
  }
  document.getElementById('class-comment-content')?.focus()
}

async function submitComment() {
  if (!commentForm.value.student_public_id || !commentForm.value.comment.trim() || commentBusy.value) return
  commentBusy.value = true
  commentError.value = ''
  commentNotice.value = ''
  try {
    await apiRequest(`${classEndpoint}/comments`, {
      method: 'POST',
      body: JSON.stringify({ ...commentForm.value, comment_date: commentForm.value.comment_date || null }),
    })
    commentNotice.value = 'Đã lưu nhận xét.'
    commentForm.value.comment = ''
    await loadComments()
  } catch (cause) {
    commentError.value = cause instanceof Error ? cause.message : 'Không thể lưu nhận xét.'
  } finally {
    commentBusy.value = false
  }
}

async function refreshJoinRequests() {
  if (managing.value) return
  managing.value = true
  try {
    const [requests, roster] = await Promise.all([
      apiRequest<JoinReqItem[]>(`${classEndpoint}/join-requests`, { cache: 'no-store' }),
      apiRequest<MemberItem[]>(`${classEndpoint}/members`, { cache: 'no-store' }),
    ])
    joinRequests.value = requests
    members.value = roster
  } finally {
    managing.value = false
  }
}

async function handleJoinReq(reqPub: string, action: 'approve' | 'reject') {
  managing.value = true
  error.value = null
  try {
    await apiRequest(`/api/v1/classes/${encodeURIComponent(classPublicId)}/join-requests/${encodeURIComponent(reqPub)}/${action}`, {
      method: 'POST',
      body: '{}',
    })
    const [requests, roster] = await Promise.all([
      apiRequest<JoinReqItem[]>(`/api/v1/classes/${encodeURIComponent(classPublicId)}/join-requests`),
      apiRequest<MemberItem[]>(`/api/v1/classes/${encodeURIComponent(classPublicId)}/members`),
    ])
    joinRequests.value = requests
    members.value = roster
  } catch (e) {
    error.value = e instanceof Error ? e.message : 'Không thể xử lý yêu cầu tham gia.'
  } finally {
    managing.value = false
  }
}

async function removeMember(member: MemberItem) {
  if (managing.value || !window.confirm(`Xóa ${member.name} khỏi lớp?`)) return
  managing.value = true
  error.value = null
  memberNotice.value = ''
  try {
    await apiRequest(`${classEndpoint}/students/${encodeURIComponent(member.user_public_id)}/remove`, { method: 'POST' })
    members.value = members.value.filter(row => row.user_public_id !== member.user_public_id)
    memberNotice.value = 'Đã xóa học sinh khỏi lớp.'
  } catch (cause) {
    error.value = cause instanceof Error ? cause.message : 'Không thể xóa học sinh khỏi lớp.'
  } finally {
    managing.value = false
  }
}
</script>

<template>
  <AppShell>
    <div class="space-y-6">
      <div v-if="loadError" class="space-y-2 rounded-2xl border border-slate-200 bg-white p-4">
        <p role="alert" class="text-sm text-red-700">{{ loadError }}</p>
        <button type="button" class="min-h-[44px] rounded-xl bg-blue-50 px-4 text-sm font-bold text-blue-700" @click="loadAll">Thử lại</button>
      </div>
      <p v-else-if="!classroom" role="status" class="text-sm text-slate-600">Đang tải lớp học…</p>
      <template v-if="classroom">
      <header v-if="isTeacher" class="teacher-class-banner relative flex min-h-[190px] flex-col justify-between gap-5 rounded-2xl p-5 text-white shadow-lg sm:min-h-[210px] sm:p-6 lg:min-h-[230px] lg:rounded-3xl lg:p-7">
        <template v-if="classroom.has_cover && !coverError">
          <img :src="coverUrl" alt="" class="absolute inset-0 h-full w-full rounded-[inherit] object-cover" @error="coverError = true">
          <div class="pointer-events-none absolute inset-0 rounded-[inherit] bg-slate-950/60"></div>
        </template>
        <div class="relative flex flex-col justify-between gap-5 lg:flex-row lg:items-start">
          <div class="min-w-0 space-y-3">
            <div class="flex flex-wrap items-center gap-2 text-xs font-bold">
              <span class="rounded-full bg-white/20 px-2.5 py-0.5">📖 {{ classroom.subject || 'Môn học' }}<template v-if="classroom.grade"> · {{ classroom.grade }}</template></span>
              <span v-if="classroom.school_year" class="rounded-full bg-white/20 px-2.5 py-0.5">{{ classroom.school_year }}</span>
              <span v-if="classroom.status === 'ARCHIVED'" class="rounded-full bg-amber-500 px-2.5 py-0.5 text-slate-950">Tạm dừng</span>
            </div>
            <h1 class="break-words text-xl font-extrabold tracking-tight text-white sm:text-2xl lg:text-[28px]">{{ classroom.name }}</h1>
            <p v-if="teacherName" class="text-sm text-blue-100">Giáo viên: <strong class="text-white">{{ teacherName }}</strong></p>
            <p v-if="classroom.description" class="line-clamp-2 whitespace-pre-line break-words text-xs leading-relaxed text-blue-100 sm:text-sm">{{ classroom.description }}</p>
          </div>
          <div class="flex shrink-0 flex-wrap items-center justify-between gap-2 rounded-2xl border border-white/20 bg-white/10 p-3 lg:w-44 lg:flex-col">
            <div class="lg:text-center">
              <span class="block text-[11px] font-bold uppercase tracking-wider text-blue-100">Mã lớp</span>
              <span class="block select-all font-mono text-xl font-extrabold tracking-widest">{{ classroom.class_code }}</span>
            </div>
            <button type="button" class="min-h-[44px] rounded-xl bg-white/20 px-3.5 text-xs font-bold hover:bg-white/30 lg:w-full" @click="copyClassCode">
              {{ copied === 'Đã chép' ? copied : 'Sao chép' }}
            </button>
            <span role="status" class="w-full text-xs text-blue-100 empty:hidden">{{ copied }}</span>
          </div>
        </div>
        <div class="relative flex flex-wrap items-center justify-between gap-3 border-t border-white/20 pt-4 sm:pt-5">
          <router-link to="/teacher/classes" class="inline-flex min-h-[44px] items-center text-sm font-bold text-white hover:underline">← Danh sách lớp</router-link>
          <div v-if="canUpdate" class="flex flex-wrap gap-2.5">
            <button type="button" class="min-h-[44px] rounded-xl bg-emerald-700 px-4 text-sm font-bold text-white hover:bg-emerald-800" @click="selectSection('manage')">Chia sẻ lớp học</button>
            <button type="button" aria-haspopup="dialog" class="min-h-[44px] rounded-xl bg-white px-4 text-sm font-bold text-slate-700 hover:bg-slate-50" @click="openEdit">Cập nhật lớp</button>
            <ClassSchedulePanel :endpoint="classEndpoint" :editable="true" />
            <ClassCoverEditor :endpoint="classEndpoint" :has-cover="Boolean(classroom.has_cover)" @changed="classCoverChanged" />
            <button type="button" aria-haspopup="dialog" class="min-h-[44px] rounded-xl bg-white px-4 text-sm font-bold text-slate-700 hover:bg-slate-50" @click="addContentDialog?.showModal()">Thêm nội dung</button>
          </div>
        </div>
      </header>
      <header v-else class="student-class-banner relative flex flex-col justify-between gap-4 rounded-2xl p-5 text-white shadow-lg sm:p-6">
        <template v-if="classroom.has_cover && !coverError">
          <img :src="coverUrl" alt="" class="absolute inset-0 h-full w-full rounded-[inherit] object-cover" @error="coverError = true">
          <div class="pointer-events-none absolute inset-0 rounded-[inherit] bg-slate-950/60"></div>
        </template>
        <div class="relative flex flex-wrap items-start justify-between gap-4">
          <div class="min-w-0 space-y-2">
            <div class="flex flex-wrap items-center gap-2 text-xs font-bold">
              <span class="rounded-full bg-white/20 px-2.5 py-0.5">📖 {{ classroom.subject || 'Môn học' }}<template v-if="classroom.grade"> · {{ classroom.grade }}</template></span>
              <span v-if="classroom.school_year" class="rounded-full bg-white/20 px-2.5 py-0.5">{{ classroom.school_year }}</span>
            </div>
            <h1 class="break-words text-xl font-extrabold tracking-tight text-white sm:text-2xl">{{ classroom.name }}</h1>
            <p v-if="teacherName" class="text-sm text-emerald-100">Giáo viên: <strong class="text-white">{{ teacherName }}</strong></p>
            <p v-if="classroom.description" class="line-clamp-2 whitespace-pre-line break-words text-xs leading-relaxed text-emerald-50 sm:text-sm">{{ classroom.description }}</p>
          </div>
          <div class="flex flex-wrap gap-2">
            <ClassSchedulePanel :endpoint="classEndpoint" :editable="false" />
            <router-link to="/student/dashboard" class="inline-flex min-h-[44px] items-center rounded-xl bg-white/20 px-4 text-sm font-semibold text-white hover:bg-white/30">← Danh sách lớp</router-link>
          </div>
        </div>
      </header>

      <div v-if="error" role="alert" class="rounded-xl border border-red-200 bg-red-50 p-3 text-sm text-red-700">{{ error }}</div>

      <dialog ref="addContentDialog" aria-labelledby="add-class-content-title" class="class-detail-dialog max-w-sm rounded-2xl bg-white p-5 shadow-xl">
        <div class="flex items-center justify-between gap-3">
          <h2 id="add-class-content-title" class="font-bold text-slate-900">Thêm nội dung vào lớp</h2>
          <button type="button" class="min-h-[44px] px-2 text-sm font-semibold" @click="addContentDialog?.close()">Đóng</button>
        </div>
        <div class="mt-2 grid gap-2">
          <button type="button" class="min-h-[44px] rounded-lg bg-slate-50 px-3 text-left text-sm font-semibold" @click="addContent('roadmap')">Thêm giai đoạn lộ trình</button>
          <button type="button" class="min-h-[44px] rounded-lg bg-slate-50 px-3 text-left text-sm font-semibold" @click="addContent('lessons')">Tạo bài giảng</button>
          <button type="button" class="min-h-[44px] rounded-lg bg-slate-50 px-3 text-left text-sm font-semibold" @click="addContent('resources')">Tải tài liệu</button>
          <RouterLink :to="{ path: '/teacher/assignments', query: { class: classPublicId, create: '1' } }" class="flex min-h-[44px] items-center rounded-lg bg-slate-50 px-3 text-sm font-semibold">Tạo bài tập</RouterLink>
          <button type="button" class="min-h-[44px] rounded-lg bg-slate-50 px-3 text-left text-sm font-semibold" @click="addContent('quizzes')">Giao bài kiểm tra</button>
          <button type="button" class="min-h-[44px] rounded-lg bg-slate-50 px-3 text-left text-sm font-semibold" @click="addContentDialog?.close(); selectSection('quizzes'); quickQuiz?.open()">Kiểm tra nhanh</button>
        </div>
      </dialog>

      <nav aria-label="Chuyên mục lớp học" class="flex items-start gap-1 rounded-2xl border border-slate-200 bg-white p-2 shadow-sm">
        <div class="flex min-w-0 flex-1 gap-2 overflow-x-auto pb-1">
          <button v-for="section in sections" :id="`class-section-${section.key}`" :key="section.key" type="button"
            :aria-current="activeTab === section.key ? 'true' : undefined" class="inline-flex min-h-[44px] shrink-0 items-center gap-1.5 rounded-xl px-3.5 text-sm font-bold"
            :class="activeTab === section.key ? 'bg-blue-600 text-white' : 'bg-slate-100 text-slate-700 hover:bg-slate-200'"
            @click="selectSection(section.key)">
            {{ section.title }}
            <span v-if="'count' in section" class="rounded-full px-2 py-0.5 text-[11px]" :class="activeTab === section.key ? 'bg-white/20' : 'bg-white'">{{ section.count }}</span>
          </button>
        </div>
        <button type="button" aria-label="Tất cả chuyên mục" aria-haspopup="dialog" class="min-h-[44px] min-w-[44px] rounded-xl text-slate-600 hover:bg-slate-100 sm:hidden" @click="sectionsDialog?.showModal()">
          <svg class="mx-auto h-5 w-5" fill="none" stroke="currentColor" viewBox="0 0 24 24" aria-hidden="true"><path stroke-linecap="round" stroke-width="2" d="M4 6h16M4 12h16M4 18h16" /></svg>
        </button>
      </nav>

      <dialog ref="sectionsDialog" aria-labelledby="class-sections-title" class="class-detail-dialog max-h-[80dvh] max-w-sm rounded-2xl border border-slate-200 bg-white p-4 shadow-xl">
        <h2 id="class-sections-title" class="mb-3 text-base font-bold text-slate-900">Tất cả chuyên mục</h2>
        <div class="grid grid-cols-2 gap-2">
          <button v-for="section in sections" :key="section.key" type="button" :aria-current="activeTab === section.key ? 'true' : undefined"
            class="min-h-[44px] rounded-xl px-2 text-sm font-semibold" :class="activeTab === section.key ? 'bg-blue-600 text-white' : 'bg-slate-100 text-slate-700'"
            @click="selectSection(section.key)">{{ section.title }}</button>
        </div>
        <form method="dialog" class="mt-3 flex justify-end"><button class="min-h-[44px] px-3 text-sm font-bold text-slate-700">Đóng</button></form>
      </dialog>

      <dialog v-if="canUpdate" ref="editDialog" aria-labelledby="class-edit-title" class="class-detail-dialog max-h-[90dvh] max-w-lg overflow-y-auto rounded-2xl border border-slate-200 bg-white p-5 shadow-xl" @cancel="savingClass && $event.preventDefault()">
        <h2 id="class-edit-title" class="mb-4 text-lg font-extrabold text-slate-900">Cập nhật lớp học</h2>
        <form class="grid gap-3 sm:grid-cols-2" @submit.prevent="saveClass">
          <label class="sm:col-span-2">Tên lớp<input v-model.trim="editForm.name" autofocus required minlength="2" maxlength="150" /></label>
          <label>Môn học<input v-model.trim="editForm.subject" maxlength="100" /></label>
          <label>Khối / Cấp<input v-model.trim="editForm.grade" maxlength="50" /></label>
          <label>Năm học<input v-model.trim="editForm.school_year" maxlength="30" /></label>
          <label>Chính sách tham gia
            <select v-model="editForm.join_policy" class="mt-1 block min-h-[44px] w-full rounded-xl border border-slate-300 px-3 text-sm font-normal text-slate-900">
              <option value="REQUIRE_APPROVAL">Giáo viên duyệt</option>
              <option value="AUTO_APPROVE">Tự động duyệt</option>
              <option value="CLOSED">Đóng tham gia</option>
            </select>
          </label>
          <label class="sm:col-span-2">Mô tả<textarea v-model.trim="editForm.description" rows="3" /></label>
          <div class="space-y-2 rounded-xl border border-slate-200 bg-slate-50 p-3 sm:col-span-2">
            <label class="flex min-h-[44px] cursor-pointer items-center gap-2 text-sm font-medium text-slate-800">
              <input v-model="editForm.public_roadmap" type="checkbox" class="!mt-0 !min-h-0 !w-auto" />
              Công khai lộ trình học trên trang lời mời
            </label>
            <label class="flex min-h-[44px] cursor-pointer items-center gap-2 text-sm font-medium text-slate-800">
              <input v-model="editForm.allow_student_posts" type="checkbox" class="!mt-0 !min-h-0 !w-auto" />
              Cho phép học sinh đăng bài trên bảng tin
            </label>
            <div class="flex flex-wrap items-center justify-between gap-2 border-t border-slate-200 pt-2 text-xs text-slate-600">
              <span>Mã lớp: <strong class="font-mono text-sm text-slate-900">{{ classroom.class_code }}</strong></span>
              <button type="button" class="min-h-[36px] rounded-lg border border-slate-300 bg-white px-2.5 font-semibold text-slate-700" @click="copyClassCode">Sao chép mã</button>
            </div>
          </div>
          <p v-if="editError" role="alert" class="text-sm text-red-700 sm:col-span-2">{{ editError }}</p>
          <div class="flex flex-wrap items-center justify-between gap-2 sm:col-span-2">
            <button v-if="classroom.member_role === 'OWNER'" type="button" :disabled="savingClass || archivingClass"
              class="min-h-[44px] rounded-xl border border-amber-300 bg-amber-50 px-3 text-xs font-bold text-amber-900"
              @click="toggleArchiveClass">
              {{ classroom.status === 'ARCHIVED' ? 'Khôi phục lớp' : 'Tạm dừng lớp' }}
            </button>
            <div class="flex gap-2">
              <button type="button" :disabled="savingClass" class="min-h-[44px] rounded-xl border border-slate-200 px-4 text-sm font-bold text-slate-700" @click="editDialog?.close()">Hủy</button>
              <button type="submit" :disabled="savingClass" class="min-h-[44px] rounded-xl bg-blue-600 px-4 text-sm font-bold text-white">{{ savingClass ? 'Đang lưu…' : 'Lưu thay đổi' }}</button>
            </div>
          </div>
        </form>
      </dialog>

      <ClassFeed v-show="activeTab === 'feed'" :endpoint="classEndpoint + '/feed'" />

      <ClassMaterials v-show="activeTab === 'lessons' || activeTab === 'resources'" ref="classMaterials" :endpoint="classEndpoint"
        :mode="activeTab === 'resources' ? 'resources' : 'lessons'" :staff="canUpdate"
        :visible="activeTab === 'lessons' || activeTab === 'resources'"
        @counts="(lessons, resources) => materialCounts = { lessons, resources }" />
      <ClassAssignments v-show="activeTab === 'assignments'" :class-id="classPublicId" :teacher="isTeacher" :visible="activeTab === 'assignments'" :students="activeStudents"
        @count="assignmentCount = $event" />
      <ClassQuickQuiz v-if="canUpdate" ref="quickQuiz" :endpoint="classEndpoint" :class-name="classroom.name"
        @created="quizNotice = 'Đã giao bài kiểm tra nhanh.'; loadAssessments()" />

      <ClassGradebook v-if="activeTab === 'gradebook' && isTeacher" :class-id="classPublicId" />
      <ClassStudentResults v-else-if="activeTab === 'results' && !isTeacher" :class-id="classPublicId" />

      <!-- Quizzes & Essay Assessments -->
      <section v-else-if="activeTab === 'quizzes'" class="space-y-4" :aria-busy="examLoading">
        <div v-if="canUpdate" class="space-y-3 rounded-2xl border border-slate-200 bg-white p-4 shadow-sm">
          <div class="flex flex-wrap items-center justify-between gap-2">
            <h2 class="font-bold text-slate-900">Kiểm tra của lớp học</h2>
            <div class="flex flex-wrap gap-2">
              <button v-if="classroom.status === 'ACTIVE'" type="button" class="min-h-[44px] rounded-xl bg-blue-700 px-3 text-sm font-semibold text-white" @click="quickQuiz?.open()">Kiểm tra nhanh</button>
              <RouterLink :to="{ path: '/teacher/quizzes', query: { class: classPublicId } }" class="inline-flex min-h-[44px] items-center rounded-xl bg-blue-50 px-3 text-sm font-semibold text-blue-700">Chọn từ đề có sẵn</RouterLink>
              <RouterLink :to="{ path: '/teacher/exam-import', query: { class: classPublicId } }" class="inline-flex min-h-[44px] items-center rounded-xl bg-blue-50 px-3 text-sm font-semibold text-blue-700">Tạo từ file</RouterLink>
              <RouterLink :to="{ path: '/teacher/essay-assessments', query: { class: classPublicId, create: '1' } }" class="inline-flex min-h-[44px] items-center rounded-xl bg-blue-50 px-3 text-sm font-semibold text-blue-700">Tạo bài nộp file</RouterLink>
            </div>
          </div>
          <div class="grid grid-cols-2 gap-2.5 sm:grid-cols-4">
            <div class="rounded-xl bg-slate-50 p-3">
              <p class="text-xs text-slate-500">Tổng bài kiểm tra</p>
              <p class="text-lg font-extrabold text-slate-900">{{ quizAssignments.length + essayTests.length }}</p>
            </div>
            <div class="rounded-xl bg-blue-50 p-3">
              <p class="text-xs text-blue-700">Trắc nghiệm trực tuyến</p>
              <p class="text-lg font-extrabold text-blue-800">{{ quizAssignments.length }}</p>
            </div>
            <div class="rounded-xl bg-indigo-50 p-3">
              <p class="text-xs text-indigo-700">Tự luận nộp file</p>
              <p class="text-lg font-extrabold text-indigo-800">{{ essayTests.length }}</p>
            </div>
            <div class="rounded-xl bg-emerald-50 p-3">
              <p class="text-xs text-emerald-700">Tổng lượt đã nộp</p>
              <p class="text-lg font-extrabold text-emerald-800">{{ totalSubmittedTests }}</p>
            </div>
          </div>
          <div class="grid gap-2 sm:grid-cols-3">
            <input v-model="examSearch" type="search" placeholder="Tìm bài kiểm tra..." aria-label="Tìm bài kiểm tra" class="min-h-[44px] rounded-xl border border-slate-300 px-3 text-sm" />
            <select v-model="examTypeFilter" aria-label="Lọc loại kiểm tra" class="min-h-[44px] rounded-xl border border-slate-300 px-3 text-sm">
              <option value="ALL">Tất cả loại bài</option>
              <option value="QUIZ">Trắc nghiệm trực tuyến</option>
              <option value="ESSAY">Tự luận nộp file</option>
            </select>
            <select v-model="examStatusFilter" aria-label="Lọc trạng thái kiểm tra" class="min-h-[44px] rounded-xl border border-slate-300 px-3 text-sm">
              <option value="ALL">Tất cả trạng thái</option>
              <option value="ACTIVE">Đang mở</option>
              <option value="UPCOMING">Chưa mở</option>
              <option value="ENDED">Đã đóng</option>
              <option value="DRAFT">Bản nháp</option>
            </select>
          </div>
        </div>
        <p v-if="quizNotice" role="status" class="text-sm text-emerald-800">{{ quizNotice }}</p>
        <p v-if="examError" role="alert" class="text-sm text-red-700">
          {{ examError }}
          <button type="button" class="min-h-[44px] px-2 font-semibold underline" @click="loadAssessments">Thử lại</button>
        </p>
        <p v-else-if="examLoading" role="status" class="text-sm text-slate-600">Đang tải bài kiểm tra…</p>
        <div v-else-if="quizAssignments.length + essayTests.length === 0" class="rounded-2xl border border-slate-200 bg-white p-6 text-sm text-slate-500">Lớp chưa có bài kiểm tra nào.</div>
        <div v-else-if="filteredQuizzes.length + filteredEssays.length === 0" class="rounded-2xl border border-slate-200 bg-white p-6 text-sm text-slate-500">Không có bài kiểm tra phù hợp bộ lọc.</div>
        <article v-for="qa in filteredQuizzes" :key="qa.public_id" class="flex flex-wrap items-center justify-between gap-3 rounded-2xl border border-slate-200 bg-white p-5 shadow-sm">
          <div class="min-w-0 space-y-1">
            <div class="flex flex-wrap items-center gap-2">
              <h3 class="font-bold text-slate-900">{{ qa.quiz_title }}</h3>
              <span class="rounded-full px-2 py-0.5 text-[11px] font-bold" :class="liveStateMeta[quizLiveState(qa)].cls">{{ liveStateMeta[quizLiveState(qa)].label }}</span>
              <span v-if="qa.is_quick_quiz" class="rounded-full bg-amber-100 px-2 py-0.5 text-[11px] font-bold text-amber-800">⚡ Kiểm tra nhanh</span>
            </div>
            <p class="text-xs text-slate-500">
              <span v-if="qa.question_count">{{ qa.question_count }} câu · </span>
              Thời gian: {{ qa.duration_minutes }} phút · Giới hạn lượt: {{ qa.attempt_limit }}
              <span v-if="!isTeacher"> · Đã làm: {{ qa.attempts_used }}/{{ qa.attempt_limit }} lượt</span>
            </p>
            <p v-if="isTeacher" class="text-xs text-slate-600">
              Đã nộp: <strong>{{ qa.submitted_count ?? 0 }}</strong>
              <span v-if="qa.in_progress_count"> · Đang làm: <strong class="text-amber-700">{{ qa.in_progress_count }}</strong></span>
              <span v-if="qa.avg_score !== null && qa.avg_score !== undefined"> · Điểm TB: <strong class="text-blue-700">{{ Number(qa.avg_score) }}/{{ Number(qa.total_score ?? 10) }}</strong></span>
            </p>
            <p v-else-if="qa.student_best_score !== null && qa.student_best_score !== undefined" class="text-xs font-semibold text-blue-700">
              Điểm cao nhất: {{ Number(qa.student_best_score) }} / {{ Number(qa.total_score ?? 10) }}đ
            </p>
            <p v-if="qa.open_at" class="text-xs text-slate-600">
              Mở lúc <time :datetime="qa.open_at">{{ dateTimeFormat.format(new Date(qa.open_at)) }}</time>
            </p>
            <p v-if="qa.close_at" class="text-xs text-slate-600">
              Đóng lúc <time :datetime="qa.close_at">{{ dateTimeFormat.format(new Date(qa.close_at)) }}</time>
            </p>
          </div>
          <div class="flex flex-wrap items-center gap-2">
            <ClassQuizOverride v-if="qa.can_set_override" :quiz="qa" :students="activeStudents" />
            <router-link v-if="isTeacher" :to="`/teacher/quizzes/${qa.quiz_public_id}/analytics`" class="inline-flex min-h-[44px] items-center rounded-xl border border-blue-600 px-4 text-sm font-semibold text-blue-600">
              Xem phổ điểm
            </router-link>
            <button v-if="isTeacher && qa.can_set_override" type="button" :disabled="examBusy" class="min-h-[44px] rounded-xl border border-red-200 px-3 text-sm font-semibold text-red-700" @click="unassignQuiz(qa)">
              Gỡ khỏi lớp
            </button>
            <template v-if="!isTeacher">
              <router-link v-if="studentQuizCta(qa).enabled" :to="`/student/quiz/${qa.public_id}`" class="inline-flex min-h-[44px] items-center rounded-xl px-4 text-sm font-semibold" :class="studentQuizCta(qa).cls">
                {{ studentQuizCta(qa).label }}
              </router-link>
              <button v-else type="button" disabled class="min-h-[44px] cursor-not-allowed rounded-xl px-4 text-sm font-semibold" :class="studentQuizCta(qa).cls">
                {{ studentQuizCta(qa).label }}
              </button>
            </template>
          </div>
        </article>
        <article v-for="essay in filteredEssays" :key="essay.public_id" class="flex flex-wrap items-center justify-between gap-3 rounded-2xl border border-slate-200 bg-white p-5 shadow-sm">
          <div class="min-w-0 space-y-1">
            <div class="flex flex-wrap items-center gap-2">
              <h3 class="break-words font-bold text-slate-900">{{ essay.title }}</h3>
              <span class="rounded-full bg-indigo-50 px-2 py-0.5 text-[11px] font-bold text-indigo-700">Tự luận nộp file</span>
              <span class="rounded-full px-2 py-0.5 text-[11px] font-bold" :class="liveStateMeta[essayLiveState(essay)].cls">{{ essayStatuses[essay.status] || essay.status }}</span>
            </div>
            <p v-if="isTeacher" class="text-xs text-slate-600">
              Đã nộp: <strong>{{ essay.submitted_count ?? 0 }}</strong> · Đã công bố điểm: <strong>{{ essay.graded_count ?? 0 }}</strong>
            </p>
            <p v-else class="text-xs text-slate-600">
              Trạng thái: <strong>{{ essay.my_score !== null && essay.my_score !== undefined ? `Đã chấm (${Number(essay.my_score)}đ)` : essay.my_submission_status ? 'Đã nộp' : 'Chưa nộp' }}</strong>
            </p>
            <p v-if="essay.due_at" class="text-xs text-slate-600">Hạn nộp {{ dateTimeFormat.format(new Date(essay.due_at)) }}</p>
          </div>
          <div class="flex flex-wrap items-center gap-2">
            <template v-if="isTeacher">
              <button v-if="essay.can_manage && essay.status === 'DRAFT'" type="button" :disabled="examBusy" class="min-h-[44px] rounded-xl bg-emerald-600 px-3 text-sm font-semibold text-white" @click="transitionEssay(essay, 'PUBLISHED')">Công bố</button>
              <button v-if="essay.can_manage && essay.status === 'PUBLISHED'" type="button" :disabled="examBusy" class="min-h-[44px] rounded-xl border border-amber-300 px-3 text-sm font-semibold text-amber-800" @click="transitionEssay(essay, 'CLOSED')">Đóng bài</button>
              <button v-if="essay.can_manage && (essay.submitted_count ?? 0) === 0" type="button" :disabled="examBusy" class="min-h-[44px] rounded-xl border border-red-200 px-3 text-sm font-semibold text-red-700" @click="deleteEssay(essay)">Xóa</button>
              <RouterLink :to="{ path: '/teacher/essay-assessments', query: { class: classPublicId, essay: essay.public_id } }" class="inline-flex min-h-[44px] items-center rounded-xl border border-blue-600 px-4 text-sm font-semibold text-blue-700">
                Bài nộp &amp; chấm điểm
              </RouterLink>
            </template>
            <RouterLink v-else :to="{ path: '/student/assignments', query: { class: classPublicId, publication: essay.public_id } }" class="inline-flex min-h-[44px] items-center rounded-xl bg-blue-600 px-4 text-sm font-semibold text-white">
              {{ essay.my_submission_status ? 'Xem bài nộp' : 'Nộp bài tự luận →' }}
            </RouterLink>
          </div>
        </article>
      </section>

      <!-- Roadmap -->
      <ClassRoadmap v-else-if="activeTab === 'roadmap'" :endpoint="classEndpoint" :phases="phases"
        :staff="canUpdate" :roster="members" @phases-changed="phases = $event" @open-section="selectSection" />

      <!-- Comments -->
      <section v-else-if="activeTab === 'comments'" class="space-y-4">
        <ClassCommentPeriod v-if="canUpdate" :endpoint="classEndpoint" :class-name="classroom.name" :students="activeStudents" :comments="comments" @saved="loadComments" />
        <form v-if="canUpdate" class="grid grid-cols-1 gap-3 rounded-2xl border border-slate-200 bg-white p-5 shadow-sm sm:grid-cols-2" @submit.prevent="submitComment">
          <h2 class="font-bold sm:col-span-2">Nhận xét học sinh</h2>
          <label class="grid gap-1 text-sm">Học sinh
            <select v-model="commentForm.student_public_id" required class="min-h-[44px] min-w-0 rounded-xl border border-slate-300 px-3 text-sm">
              <option value="">Chọn học sinh</option>
              <option v-for="m in activeStudents" :key="m.user_public_id" :value="m.user_public_id">{{ m.name }}</option>
            </select>
          </label>
          <label class="grid gap-1 text-sm">Loại nhận xét
            <select v-model="commentForm.period_type" class="min-h-[44px] rounded-xl border border-slate-300 px-3 text-sm">
              <option v-for="(label, period) in periodLabels" :key="period" :value="period">{{ label }}</option>
            </select>
          </label>
          <label class="grid gap-1 text-sm">Kỳ nhận xét
            <input v-model="commentForm.period_key" type="text" maxlength="100" :required="commentForm.period_type !== 'MONTHLY'" placeholder="Mặc định là tháng hiện tại" class="min-h-[44px] rounded-xl border border-slate-300 px-3 text-sm" />
          </label>
          <label class="grid gap-1 text-sm">Ngày nhận xét
            <input v-model="commentForm.comment_date" type="date" class="min-h-[44px] min-w-0 rounded-xl border border-slate-300 px-3 text-sm" />
          </label>
          <label class="grid gap-1 text-sm sm:col-span-2">Tiêu đề
            <input v-model="commentForm.title" maxlength="200" class="min-h-[44px] rounded-xl border border-slate-300 px-3 text-sm" />
          </label>
          <label class="grid gap-1 text-sm sm:col-span-2">Nội dung nhận xét
            <textarea id="class-comment-content" v-model="commentForm.comment" rows="3" required maxlength="10000" class="rounded-xl border border-slate-300 p-3 text-sm" />
          </label>
          <button type="submit" :disabled="commentBusy" class="min-h-[44px] rounded-xl bg-blue-700 px-4 text-sm font-semibold text-white disabled:opacity-60">Lưu nhận xét</button>
        </form>

        <p v-if="commentNotice" role="status" class="text-sm text-emerald-800">{{ commentNotice }}</p>
        <p v-if="commentError" role="alert" class="text-sm text-red-700">{{ commentError }}</p>
        <p v-else-if="commentsLoading" role="status" class="text-sm text-slate-600">Đang tải nhận xét…</p>
        <p v-else-if="!comments.length" class="text-sm text-slate-600">Chưa có nhận xét.</p>
        <div v-for="c in comments" :key="c.public_id" class="space-y-1.5 rounded-2xl border border-slate-200 bg-white p-5 shadow-sm">
          <div class="flex flex-wrap items-center justify-between gap-2">
            <p class="text-sm font-bold text-slate-900">
              {{ c.student_name }}
              <span class="font-normal text-slate-500">· {{ c.title || c.period_key }}</span>
            </p>
            <span class="rounded-full bg-blue-50 px-2.5 py-0.5 text-xs font-semibold text-blue-700">{{ periodLabels[c.period_type] || c.period_type }}</span>
          </div>
          <p class="text-xs text-slate-500">
            Giáo viên: <strong>{{ c.teacher_name }}</strong>
            <span v-if="c.comment_date"> · Ngày {{ c.comment_date.split('-').reverse().join('/') }}</span>
          </p>
          <p class="mt-1 whitespace-pre-wrap break-words text-sm text-slate-700">{{ c.comment }}</p>
          <button v-if="canUpdate && members.some(member => member.user_public_id === c.student_public_id && member.status === 'ACTIVE')"
            type="button" class="min-h-[44px] text-sm font-semibold text-blue-700" @click="editComment(c)">Sửa nhận xét</button>
        </div>
      </section>

      <!-- Teacher Members & Invite -->
      <section v-else-if="activeTab === 'manage' && isTeacher" class="space-y-6">
        <ClassInvitationPanel v-if="canUpdate" :endpoint="classEndpoint" :join-policy="classroom.join_policy" />
        <ClassTeachingStaff v-if="classroom.member_role === 'OWNER'" :endpoint="classEndpoint"
          :members="members.filter(member => member.status === 'ACTIVE' && ['OWNER', 'TEACHER', 'ASSISTANT'].includes(member.role))" @changed="loadAll" />

        <div class="rounded-2xl border border-slate-200 bg-white p-5 shadow-sm">
          <div class="mb-3 flex flex-wrap items-center justify-between gap-2">
            <h2 class="font-bold text-slate-900">Yêu cầu tham gia ({{ joinRequests.filter((r) => r.status === 'PENDING').length }} chờ duyệt)</h2>
            <button type="button" :disabled="managing" class="min-h-[40px] rounded-lg border border-slate-200 px-3 text-xs font-semibold text-slate-700 hover:bg-slate-50" @click="refreshJoinRequests">Làm mới</button>
          </div>
          <p v-if="!joinRequests.length" class="text-sm text-slate-500">Không có yêu cầu tham gia nào.</p>
          <div v-for="r in joinRequests" :key="r.public_id" class="flex flex-wrap items-center justify-between gap-2 border-t border-slate-100 py-2.5 text-sm">
            <div>
              <p class="font-semibold text-slate-900">{{ r.user_name }} <span class="ml-1 rounded bg-slate-100 px-2 py-0.5 text-xs font-medium text-slate-700">{{ joinReqStatuses[r.status] || r.status }}</span></p>
              <p class="text-xs text-slate-500">
                <span v-if="r.user_email">{{ r.user_email }}</span>
                <span v-if="r.created_at"> · {{ dateTimeFormat.format(new Date(r.created_at)) }}</span>
              </p>
            </div>
            <div v-if="r.status === 'PENDING'" class="flex gap-2">
              <button type="button" :disabled="managing" class="min-h-[44px] rounded-lg bg-emerald-600 px-3 py-1 text-xs font-semibold text-white" @click="handleJoinReq(r.public_id, 'approve')">Duyệt</button>
              <button type="button" :disabled="managing" class="min-h-[44px] rounded-lg bg-red-600 px-3 py-1 text-xs font-semibold text-white" @click="handleJoinReq(r.public_id, 'reject')">Từ chối</button>
            </div>
          </div>
        </div>

        <div class="rounded-2xl border border-slate-200 bg-white p-5 shadow-sm">
          <h2 class="mb-3 font-bold text-slate-900">Thành viên lớp ({{ activeStudents.length }} học sinh · {{ activeMemberCount }} tổng)</h2>
          <div class="mb-3 grid gap-2 sm:grid-cols-2">
            <label class="text-sm">Tìm thành viên
              <input v-model="memberSearch" type="search" placeholder="Tên hoặc email..." class="block min-h-[44px] w-full rounded-lg border px-2" />
            </label>
            <label class="text-sm">Vai trò
              <select v-model="memberRole" class="block min-h-[44px] w-full rounded-lg border px-2">
                <option value="">Tất cả vai trò</option>
                <option v-for="(roleLabel, role) in roles" :key="role" :value="role">{{ roleLabel }}</option>
              </select>
            </label>
          </div>
          <p v-if="memberNotice" role="status" class="mb-2 text-sm text-emerald-800">{{ memberNotice }}</p>
          <p v-if="!filteredMembers.length" class="text-sm text-slate-600">Không tìm thấy thành viên.</p>
          <div class="divide-y divide-slate-100 text-sm">
            <div v-for="m in filteredMembers" :key="m.user_public_id" class="flex flex-wrap items-center justify-between gap-2 py-2.5">
              <div class="flex min-w-0 items-center gap-3">
                <img v-if="m.avatar_url" :src="m.avatar_url" alt="" class="h-9 w-9 shrink-0 rounded-full object-cover" />
                <span v-else class="inline-flex h-9 w-9 shrink-0 items-center justify-center rounded-full bg-blue-100 text-xs font-bold text-blue-700">{{ m.name.slice(0, 1).toUpperCase() }}</span>
                <div class="min-w-0">
                  <p class="truncate font-semibold text-slate-900">{{ m.name }}</p>
                  <p class="truncate text-xs text-slate-500">
                    <span v-if="m.email">{{ m.email }}</span>
                    <span v-if="m.joined_at"> · Tham gia: {{ shortDateFormat.format(new Date(m.joined_at)) }}</span>
                  </p>
                </div>
              </div>
              <div class="flex flex-wrap items-center gap-2">
                <span class="rounded bg-slate-100 px-2 py-0.5 text-xs font-semibold text-slate-700">{{ roles[m.role] || m.role }} · {{ m.status === 'ACTIVE' ? 'Đang hoạt động' : 'Chờ duyệt' }}</span>
                <button v-if="canUpdate && m.role === 'STUDENT' && m.status === 'ACTIVE'" type="button" :disabled="managing"
                  :aria-label="`Xóa ${m.name} khỏi lớp`" class="min-h-[44px] rounded-lg border px-3 text-xs font-semibold text-red-700"
                  @click="removeMember(m)">Xóa khỏi lớp</button>
              </div>
            </div>
          </div>
        </div>
      </section>
      </template>
    </div>
  </AppShell>
</template>

<style scoped>
.teacher-class-banner {
  background-image: linear-gradient(to right, #2563eb, #1d4ed8, #3730a3);
}

.student-class-banner {
  background-image: linear-gradient(to right, #059669, #047857, #0f766e);
}

.teacher-class-banner::before,
.student-class-banner::before {
  position: absolute;
  inset: 0;
  border-radius: inherit;
  background: radial-gradient(#fff 1px, transparent 1px) 0 0 / 16px 16px;
  opacity: 0.1;
  pointer-events: none;
  content: '';
}

.class-detail-dialog {
  width: calc(100% - 2rem);
  margin: auto;
}

.class-detail-dialog::backdrop {
  background: rgb(15 23 42 / 55%);
}

.class-detail-dialog label {
  display: block;
  color: #475569;
  font-size: 0.875rem;
  font-weight: 600;
}

.class-detail-dialog input,
.class-detail-dialog textarea {
  display: block;
  width: 100%;
  min-height: 44px;
  margin-top: 0.25rem;
  padding: 0.5rem 0.75rem;
  border: 1px solid #cbd5e1;
  border-radius: 0.75rem;
  color: #0f172a;
}
</style>

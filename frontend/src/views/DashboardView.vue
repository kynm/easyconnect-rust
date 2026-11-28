<script setup lang="ts">
import { computed, onMounted, onUnmounted, ref, watch } from 'vue'
import { useRouter } from 'vue-router'
import AppShell from '../components/AppShell.vue'
import { useAuthStore } from '../stores/auth'
import {
  apiRequest,
  type ClassItem,
  type DashboardClassItem,
  type DashboardPayload,
  type TeacherDashboardPayload,
  type UpcomingLessonItem
} from '../services/api'
import { WORKSPACE_ICONS } from '../data/workspaceIcons'

const auth = useAuthStore()
const router = useRouter()
const studentClasses = ref<ClassItem[]>([])
const dashboard = ref<DashboardPayload | null>(null)
const failedCovers = ref<Record<string, boolean>>({})
const loading = ref(true)
const error = ref(false)
const isTeacher = computed(() => auth.user?.active_workspace_role === 'teacher')
let activeLoad: AbortController | null = null

const today = new Intl.DateTimeFormat('vi-VN', {
  dateStyle: 'full',
  timeZone: 'Asia/Ho_Chi_Minh'
}).format(new Date())

const teacherDashboard = computed<TeacherDashboardPayload | null>(() =>
  dashboard.value && dashboard.value.role === 'teacher' ? dashboard.value : null
)

const teacherClasses = computed<DashboardClassItem[]>(() => teacherDashboard.value?.classes ?? [])
const upcomingLessons = computed<UpcomingLessonItem[]>(() => teacherDashboard.value?.upcoming_lessons ?? [])
const recentQuizzes = computed(() => teacherDashboard.value?.recent_quizzes ?? [])
const recentActivities = computed(() => teacherDashboard.value?.recent_activities ?? [])

const studentMetrics = [
  { key: 'enrolled_classes', label: 'Lớp học' },
  { key: 'submitted_assignments', label: 'Bài tập đã nộp' },
  { key: 'completed_quizzes', label: 'Bài kiểm tra đã làm' }
] as const

const teacherActions = [
  { to: '/teacher/classes', label: 'Tạo lớp', icon: 'classes', color: 'border-blue-100 bg-blue-50/90 text-blue-800 hover:bg-blue-100/80', badge: 'bg-blue-600 text-white' },
  { to: '/teacher/assignments', label: 'Tạo bài tập', icon: 'assignments', color: 'border-sky-100 bg-sky-50/90 text-sky-800 hover:bg-sky-100/80', badge: 'bg-sky-600 text-white' },
  { to: '/teacher/exam-import', label: 'Nhập đề Word/Excel', icon: 'import', color: 'border-indigo-100 bg-indigo-50/90 text-indigo-800 hover:bg-indigo-100/80', badge: 'bg-indigo-600 text-white' },
  { to: '/teacher/questions', label: 'Ngân hàng câu hỏi', icon: 'questions', color: 'border-orange-100 bg-orange-50/90 text-orange-800 hover:bg-orange-100/80', badge: 'bg-orange-600 text-white' },
  { to: '/teacher/quizzes', label: 'Tạo Quiz', icon: 'quizzes', color: 'border-violet-100 bg-violet-50/90 text-violet-800 hover:bg-violet-100/80', badge: 'bg-violet-600 text-white' },
  { to: '/teacher/content', label: 'Kho học liệu', icon: 'content', color: 'border-rose-100 bg-rose-50/90 text-rose-800 hover:bg-rose-100/80', badge: 'bg-rose-600 text-white' }
] as const

const studentActions = [
  { to: '/student/dashboard#classes', label: 'Lớp học của em', icon: 'content', color: 'border-emerald-100 bg-emerald-50 text-emerald-800' },
  { to: '/student/assignments', label: 'Xem và nộp bài tập', icon: 'assignments', color: 'border-rose-100 bg-rose-50 text-rose-800' },
  { to: '/student/account', label: 'Lịch sử kiểm tra', icon: 'quizzes', color: 'border-indigo-100 bg-indigo-50 text-indigo-800' },
  { to: '/student/join-class', label: 'Tham gia lớp', icon: 'join', color: 'border-blue-100 bg-blue-50 text-blue-800' }
] as const

const activityLabels: Record<string, string> = {
  CLASS_CREATED: 'Tạo lớp học mới',
  CLASS_CREATE: 'Tạo lớp học mới',
  CLASS_CREATED_RUST: 'Tạo lớp học mới',
  CLASS_UPDATE: 'Cập nhật thông tin lớp học',
  CLASS_UPDATED: 'Cập nhật thông tin lớp học',
  CLASS_ARCHIVE: 'Lưu trữ lớp học',
  CLASS_UNARCHIVE: 'Khôi phục lớp học',
  CLASS_SCHEDULE_UPDATE: 'Cập nhật lịch dạy lớp học',
  CLASS_COVER_UPDATE: 'Cập nhật ảnh bìa lớp học',
  CLASS_INVITATION_CONFIGURED: 'Cấu hình lời mời tham gia lớp',
  USER_REGISTER: 'Đăng ký tài khoản',
  USER_REGISTER_RUST: 'Đăng ký tài khoản',
  USER_LOGIN: 'Đăng nhập tài khoản',
  USER_LOGIN_PASSWORD: 'Đăng nhập tài khoản',
  USER_LOGOUT: 'Đăng xuất tài khoản',
  ASSIGNMENT_CREATED: 'Tạo bài tập mới',
  ASSIGNMENT_PUBLISH: 'Giao bài tập cho lớp',
  ASSIGNMENT_PUBLISHED: 'Giao bài tập cho lớp',
  SUBMISSION_GRADED: 'Chấm điểm bài nộp',
  QUIZ_CREATED: 'Tạo đề kiểm tra mới',
  QUIZ_ASSIGNED: 'Giao đề kiểm tra cho lớp'
}

function classRoleMeta(cls: DashboardClassItem): { label: string; badgeClass: string } {
  if (cls.is_owner) {
    return { label: 'Chủ nhiệm', badgeClass: 'border-blue-200 bg-blue-50 text-blue-700' }
  }
  const role = cls.member_role.toUpperCase()
  if (role === 'OWNER') {
    return { label: 'Đồng quản lý', badgeClass: 'border-emerald-200 bg-emerald-50 text-emerald-700' }
  }
  if (role === 'ASSISTANT') {
    return { label: 'Trợ giảng', badgeClass: 'border-amber-200 bg-amber-50 text-amber-700' }
  }
  return { label: 'Giáo viên giảng dạy', badgeClass: 'border-purple-200 bg-purple-50 text-purple-700' }
}

function formatDayBadge(dayOfWeek: number): string {
  return dayOfWeek === 8 ? 'CN' : `T${dayOfWeek}`
}

function formatShortDate(isoDate: string): string {
  const parts = isoDate.split('-')
  if (parts.length !== 3) return isoDate
  return `${parts[2]}/${parts[1]}`
}

function lessonStatusLabel(lesson: UpcomingLessonItem): string {
  if (lesson.status === 'ongoing') return 'Đang diễn ra'
  if (lesson.status === 'today') return 'Hôm nay'
  return `Còn ${lesson.days_until} ngày`
}

function formatDateTime(iso: string | null): string {
  if (!iso) return 'Không giới hạn'
  const date = new Date(iso)
  if (Number.isNaN(date.getTime())) return iso
  return new Intl.DateTimeFormat('vi-VN', {
    hour: '2-digit',
    minute: '2-digit',
    day: '2-digit',
    month: '2-digit',
    timeZone: 'Asia/Ho_Chi_Minh'
  }).format(date)
}

function formatActivityLabel(action: string): string {
  return activityLabels[action] ?? action.replace(/_/g, ' ').toLowerCase().replace(/^\w/, (c) => c.toUpperCase())
}

function markCoverFailed(publicId: string) {
  failedCovers.value = { ...failedCovers.value, [publicId]: true }
}

const studentCountSubtitle = computed(() => {
  const stats = teacherDashboard.value?.stats
  if (!stats) return 'Học sinh trong các lớp'
  if (stats.unique_students > 0 && stats.unique_students < stats.total_students) {
    return `${stats.unique_students} học sinh duy nhất trong các lớp`
  }
  return 'Học sinh trong các lớp'
})

async function load() {
  activeLoad?.abort()
  const request = new AbortController()
  activeLoad = request
  loading.value = true
  error.value = false
  dashboard.value = null
  studentClasses.value = []
  failedCovers.value = {}
  try {
    if (isTeacher.value) {
      const dashResult = await apiRequest<DashboardPayload>('/api/v1/dashboard', { signal: request.signal })
      if (!request.signal.aborted) {
        dashboard.value = dashResult
      }
    } else {
      const [clsList, dashResult] = await Promise.all([
        apiRequest<ClassItem[]>('/api/v1/classes', { signal: request.signal }),
        apiRequest<DashboardPayload>('/api/v1/dashboard', { signal: request.signal })
      ])
      if (!request.signal.aborted) {
        studentClasses.value = clsList
        dashboard.value = dashResult
      }
    }
  } catch {
    if (!request.signal.aborted) error.value = true
  } finally {
    if (!request.signal.aborted) loading.value = false
  }
}

onMounted(async () => {
  if (!auth.loaded) await auth.fetchSession()
  if (!auth.user) {
    await router.replace('/login')
    return
  }
})

watch(
  () => [auth.user?.public_id, auth.user?.active_workspace_public_id, auth.user?.active_workspace_role],
  () => { if (auth.user) void load() },
  { immediate: true }
)

onUnmounted(() => activeLoad?.abort())
</script>

<template>
  <AppShell>
    <div class="space-y-4 sm:space-y-5">
      <!-- Greeting Banner -->
      <section v-if="isTeacher" class="flex flex-wrap items-center justify-between gap-3 rounded-2xl border border-blue-200/80 bg-gradient-to-r from-blue-50 via-sky-50/80 to-cyan-50 px-4 py-3.5 sm:gap-4 sm:p-5" aria-labelledby="teacher-greeting">
        <div class="flex min-w-0 items-center gap-3">
          <span class="grid h-10 w-10 shrink-0 place-items-center rounded-full bg-sky-200/90" aria-hidden="true">
            <svg class="h-6 w-6 text-sky-700" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round">
              <circle cx="12" cy="12" r="4" fill="#38bdf8" />
              <path d="M12 2v2m0 16v2M4.93 4.93l1.41 1.41m11.32 11.32l1.41 1.41M2 12h2m16 0h2M6.34 17.66l-1.41 1.41m14.14-14.14l-1.41 1.41" />
            </svg>
          </span>
          <div class="min-w-0">
            <h1 id="teacher-greeting" class="break-words text-lg font-extrabold text-slate-900 sm:text-2xl">Chào {{ auth.user?.name }}!</h1>
            <p class="mt-0.5 text-xs text-slate-600 sm:text-sm">Chúc bạn có một ngày giảng dạy hiệu quả!</p>
          </div>
        </div>
        <div class="inline-flex items-center gap-2 rounded-xl border border-blue-100 bg-white/80 px-3 py-1.5 text-xs font-semibold text-blue-700">
          <svg aria-hidden="true" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" class="h-4 w-4 shrink-0">
            <path :d="WORKSPACE_ICONS.schedule" />
          </svg>
          <span>{{ today }}</span>
        </div>
      </section>

      <section v-else class="rounded-2xl border border-[#d5ecdf] bg-gradient-to-r from-[#eafaf4] via-[#f0f9ff] to-[#e4f2fe] p-4 sm:rounded-3xl sm:p-6" aria-labelledby="student-greeting">
        <p class="text-xs font-semibold text-slate-600 sm:text-sm">Chào em,</p>
        <div class="mt-1 flex flex-wrap items-center gap-2.5">
          <h1 id="student-greeting" class="break-words text-xl font-extrabold tracking-tight text-[#172033] sm:text-3xl">{{ auth.user?.name }}!</h1>
          <span class="rounded-full border border-emerald-200 bg-emerald-50 px-2.5 py-0.5 text-xs font-bold text-emerald-800">Đang ở: Học sinh</span>
        </div>
        <div v-if="dashboard && dashboard.role === 'student'" class="mt-4 flex flex-wrap gap-2.5">
          <div v-for="metric in studentMetrics" :key="metric.key" class="rounded-xl border border-emerald-100 bg-white px-3.5 py-2 text-xs font-semibold text-slate-600">
            <strong class="mr-1 text-sm text-slate-900">{{ dashboard.stats[metric.key] }}</strong> {{ metric.label }}
          </div>
        </div>
      </section>

      <!-- Teacher Error State (never render 0s when API fails) -->
      <section v-if="isTeacher && error" role="alert" class="flex flex-wrap items-center justify-between gap-3 rounded-2xl border border-red-200 bg-red-50 p-4 text-sm text-red-800">
        <div>
          <p class="font-bold">Không thể tải dữ liệu Dashboard giáo viên.</p>
          <p class="mt-0.5 text-xs text-red-700">Vui lòng kiểm tra kết nối mạng hoặc thử tải lại dữ liệu.</p>
        </div>
        <button type="button" class="min-h-[44px] rounded-xl bg-red-600 px-4 text-xs font-bold text-white hover:bg-red-700" @click="load">
          Thử lại
        </button>
      </section>

      <!-- Teacher Metrics Loading Skeleton -->
      <section v-else-if="isTeacher && loading" aria-label="Đang tải thống kê giảng dạy" class="grid grid-cols-2 gap-3 lg:grid-cols-3">
        <div v-for="n in 6" :key="n" class="min-h-[112px] animate-pulse rounded-2xl border border-slate-200 bg-white p-4">
          <div class="flex items-center gap-3">
            <div class="h-10 w-10 rounded-xl bg-slate-200" />
            <div class="flex-1 space-y-2">
              <div class="h-3 w-24 rounded bg-slate-200" />
              <div class="h-6 w-14 rounded bg-slate-200" />
            </div>
          </div>
          <div class="mt-3 h-2.5 w-32 rounded bg-slate-100" />
        </div>
      </section>

      <!-- Teacher Metrics (6 cards: 4 restored core stats + 2 preserved new stats) -->
      <section v-else-if="isTeacher && teacherDashboard" class="grid grid-cols-2 gap-2.5 sm:gap-3 lg:grid-cols-3" aria-label="Tổng quan giảng dạy">
        <!-- 1. Lớp đang dạy + Quota progress -->
        <RouterLink to="/teacher/classes" class="group flex min-w-0 flex-col justify-between rounded-2xl border border-slate-200 bg-white p-3.5 shadow-sm transition hover:border-blue-300 hover:shadow-md sm:p-4">
          <div class="flex items-start justify-between gap-2">
            <div class="flex min-w-0 items-center gap-2.5 sm:gap-3">
              <span class="grid h-9 w-9 shrink-0 place-items-center rounded-xl bg-blue-50 text-blue-700 sm:h-10 sm:w-10">
                <svg aria-hidden="true" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" class="h-5 w-5"><path :d="WORKSPACE_ICONS.classes" /></svg>
              </span>
              <div class="min-w-0">
                <h2 class="text-xs font-semibold leading-tight text-slate-600">Lớp đang dạy</h2>
                <p class="mt-0.5 text-xl font-extrabold tabular-nums text-slate-900 sm:text-2xl">
                  {{ teacherDashboard.stats.active_classes }}
                  <span v-if="teacherDashboard.stats.active_classes === teacherDashboard.quota.active_classes_count" class="text-sm font-semibold text-slate-400">
                    / {{ teacherDashboard.quota.max_active_classes ?? '∞' }}
                  </span>
                </p>
              </div>
            </div>
            <svg aria-hidden="true" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" class="h-4 w-4 shrink-0 text-slate-400 transition group-hover:translate-x-0.5 group-hover:text-blue-600"><path :d="WORKSPACE_ICONS.arrowRight" /></svg>
          </div>
          <div class="mt-3 space-y-1.5">
            <div class="flex items-center justify-between gap-2 text-[11px] text-slate-500">
              <span class="truncate">
                {{ teacherDashboard.stats.active_classes !== teacherDashboard.quota.active_classes_count
                  ? `Hạn mức sở hữu: ${teacherDashboard.quota.active_classes_count}/${teacherDashboard.quota.max_active_classes ?? '∞'}`
                  : `Gói ${teacherDashboard.quota.package_name}` }}
              </span>
              <span class="shrink-0 font-bold tabular-nums text-blue-700">
                {{ teacherDashboard.quota.max_active_classes == null ? 'Không giới hạn' : `${teacherDashboard.quota.percent}%` }}
              </span>
            </div>
            <div class="h-1.5 w-full overflow-hidden rounded-full bg-slate-100" role="progressbar" aria-label="Hạn mức lớp đang sử dụng" aria-valuemin="0" aria-valuemax="100" :aria-valuenow="teacherDashboard.quota.percent">
              <div class="h-full rounded-full transition-all duration-300"
                :class="teacherDashboard.quota.max_active_classes == null ? 'bg-emerald-500' : teacherDashboard.quota.percent >= 100 ? 'bg-amber-500' : 'bg-blue-600'"
                :style="{ width: `${teacherDashboard.quota.percent}%` }" />
            </div>
          </div>
        </RouterLink>

        <!-- 2. Tổng học sinh -->
        <RouterLink to="/teacher/classes" class="group flex min-w-0 flex-col justify-between rounded-2xl border border-slate-200 bg-white p-3.5 shadow-sm transition hover:border-emerald-300 hover:shadow-md sm:p-4">
          <div class="flex items-start justify-between gap-2">
            <div class="flex min-w-0 items-center gap-2.5 sm:gap-3">
              <span class="grid h-9 w-9 shrink-0 place-items-center rounded-xl bg-emerald-50 text-emerald-700 sm:h-10 sm:w-10">
                <svg aria-hidden="true" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" class="h-5 w-5"><path :d="WORKSPACE_ICONS.users" /></svg>
              </span>
              <div class="min-w-0">
                <h2 class="text-xs font-semibold leading-tight text-slate-600">Tổng học sinh</h2>
                <p class="mt-0.5 text-xl font-extrabold tabular-nums text-slate-900 sm:text-2xl">{{ teacherDashboard.stats.total_students }}</p>
              </div>
            </div>
            <svg aria-hidden="true" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" class="h-4 w-4 shrink-0 text-slate-400 transition group-hover:translate-x-0.5 group-hover:text-emerald-600"><path :d="WORKSPACE_ICONS.arrowRight" /></svg>
          </div>
          <p class="mt-3 truncate text-[11px] text-slate-500">{{ studentCountSubtitle }}</p>
        </RouterLink>

        <!-- 3. Bài cần chấm -->
        <RouterLink to="/teacher/assignments" class="group flex min-w-0 flex-col justify-between rounded-2xl border border-slate-200 bg-white p-3.5 shadow-sm transition hover:border-orange-300 hover:shadow-md sm:p-4">
          <div class="flex items-start justify-between gap-2">
            <div class="flex min-w-0 items-center gap-2.5 sm:gap-3">
              <span class="grid h-9 w-9 shrink-0 place-items-center rounded-xl bg-orange-50 text-orange-700 sm:h-10 sm:w-10">
                <svg aria-hidden="true" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" class="h-5 w-5"><path :d="WORKSPACE_ICONS.assignments" /></svg>
              </span>
              <div class="min-w-0">
                <h2 class="text-xs font-semibold leading-tight text-slate-600">Bài cần chấm</h2>
                <p class="mt-0.5 text-xl font-extrabold tabular-nums text-slate-900 sm:text-2xl">{{ teacherDashboard.stats.pending_submissions }}</p>
              </div>
            </div>
            <svg aria-hidden="true" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" class="h-4 w-4 shrink-0 text-slate-400 transition group-hover:translate-x-0.5 group-hover:text-orange-600"><path :d="WORKSPACE_ICONS.arrowRight" /></svg>
          </div>
          <p class="mt-3 truncate text-[11px] text-slate-500">Bài nộp đang chờ chấm</p>
        </RouterLink>

        <!-- 4. Lời mời chờ duyệt -->
        <RouterLink to="/teacher/classes" class="group flex min-w-0 flex-col justify-between rounded-2xl border border-slate-200 bg-white p-3.5 shadow-sm transition hover:border-violet-300 hover:shadow-md sm:p-4">
          <div class="flex items-start justify-between gap-2">
            <div class="flex min-w-0 items-center gap-2.5 sm:gap-3">
              <span class="grid h-9 w-9 shrink-0 place-items-center rounded-xl bg-violet-50 text-violet-700 sm:h-10 sm:w-10">
                <svg aria-hidden="true" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" class="h-5 w-5"><path :d="WORKSPACE_ICONS.join" /></svg>
              </span>
              <div class="min-w-0">
                <h2 class="text-xs font-semibold leading-tight text-slate-600">Lời mời chờ duyệt</h2>
                <p class="mt-0.5 text-xl font-extrabold tabular-nums text-slate-900 sm:text-2xl">{{ teacherDashboard.stats.pending_join_requests }}</p>
              </div>
            </div>
            <svg aria-hidden="true" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" class="h-4 w-4 shrink-0 text-slate-400 transition group-hover:translate-x-0.5 group-hover:text-violet-600"><path :d="WORKSPACE_ICONS.arrowRight" /></svg>
          </div>
          <p class="mt-3 truncate text-[11px] text-slate-500">Học sinh xin vào lớp</p>
        </RouterLink>

        <!-- 5. Đề kiểm tra (preserved from new dashboard) -->
        <RouterLink to="/teacher/quizzes" class="group flex min-w-0 flex-col justify-between rounded-2xl border border-slate-200 bg-white p-3.5 shadow-sm transition hover:border-teal-300 hover:shadow-md sm:p-4">
          <div class="flex items-start justify-between gap-2">
            <div class="flex min-w-0 items-center gap-2.5 sm:gap-3">
              <span class="grid h-9 w-9 shrink-0 place-items-center rounded-xl bg-teal-50 text-teal-700 sm:h-10 sm:w-10">
                <svg aria-hidden="true" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" class="h-5 w-5"><path :d="WORKSPACE_ICONS.quizzes" /></svg>
              </span>
              <div class="min-w-0">
                <h2 class="text-xs font-semibold leading-tight text-slate-600">Đề kiểm tra</h2>
                <p class="mt-0.5 text-xl font-extrabold tabular-nums text-slate-900 sm:text-2xl">{{ teacherDashboard.stats.total_quizzes }}</p>
              </div>
            </div>
            <svg aria-hidden="true" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" class="h-4 w-4 shrink-0 text-slate-400 transition group-hover:translate-x-0.5 group-hover:text-teal-600"><path :d="WORKSPACE_ICONS.arrowRight" /></svg>
          </div>
          <p class="mt-3 truncate text-[11px] text-slate-500">Bộ đề kiểm tra đã tạo</p>
        </RouterLink>

        <!-- 6. Bài tập (preserved from new dashboard) -->
        <RouterLink to="/teacher/assignments" class="group flex min-w-0 flex-col justify-between rounded-2xl border border-slate-200 bg-white p-3.5 shadow-sm transition hover:border-amber-300 hover:shadow-md sm:p-4">
          <div class="flex items-start justify-between gap-2">
            <div class="flex min-w-0 items-center gap-2.5 sm:gap-3">
              <span class="grid h-9 w-9 shrink-0 place-items-center rounded-xl bg-amber-50 text-amber-700 sm:h-10 sm:w-10">
                <svg aria-hidden="true" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" class="h-5 w-5"><path :d="WORKSPACE_ICONS.content" /></svg>
              </span>
              <div class="min-w-0">
                <h2 class="text-xs font-semibold leading-tight text-slate-600">Bài tập</h2>
                <p class="mt-0.5 text-xl font-extrabold tabular-nums text-slate-900 sm:text-2xl">{{ teacherDashboard.stats.total_assignments }}</p>
              </div>
            </div>
            <svg aria-hidden="true" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" class="h-4 w-4 shrink-0 text-slate-400 transition group-hover:translate-x-0.5 group-hover:text-amber-600"><path :d="WORKSPACE_ICONS.arrowRight" /></svg>
          </div>
          <p class="mt-3 truncate text-[11px] text-slate-500">Bài tập đã tạo</p>
        </RouterLink>
      </section>

      <!-- Quick Actions -->
      <section class="space-y-3 rounded-2xl border border-slate-200 bg-white p-3.5 shadow-sm sm:p-4" aria-labelledby="quick-actions-title">
        <div class="flex flex-wrap items-center justify-between gap-2">
          <div class="flex items-center gap-2.5">
            <span v-if="isTeacher" class="grid h-8 w-8 shrink-0 place-items-center rounded-xl bg-amber-50 text-amber-500" aria-hidden="true">
              <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" class="h-5 w-5"><path :d="WORKSPACE_ICONS.bolt" /></svg>
            </span>
            <div>
              <h2 id="quick-actions-title" class="font-extrabold text-slate-900">Thao tác nhanh</h2>
              <p v-if="isTeacher" class="text-xs text-slate-600">Các chức năng thường dùng trong giảng dạy</p>
            </div>
          </div>
          <RouterLink v-if="isTeacher" to="/teacher/classes" class="inline-flex min-h-[36px] items-center gap-1 rounded-full border border-slate-200 bg-white px-3 text-xs font-bold text-blue-700 hover:border-blue-200 hover:bg-blue-50">
            Xem tất cả →
          </RouterLink>
        </div>
        <nav v-if="isTeacher" class="grid grid-cols-2 gap-2 sm:grid-cols-3 xl:grid-cols-6" aria-label="Thao tác nhanh">
          <RouterLink v-for="action in teacherActions" :key="action.to" :to="action.to"
            class="flex min-h-[60px] min-w-0 items-center gap-2.5 rounded-xl border p-2.5 text-xs font-bold transition hover:shadow-sm sm:p-3" :class="action.color">
            <span class="grid h-8 w-8 shrink-0 place-items-center rounded-lg shadow-sm" :class="action.badge">
              <svg aria-hidden="true" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" class="h-4 w-4"><path :d="WORKSPACE_ICONS[action.icon]" /></svg>
            </span>
            <span class="min-w-0 break-words leading-snug">{{ action.label }}</span>
          </RouterLink>
        </nav>
        <nav v-else class="grid grid-cols-2 gap-2 sm:grid-cols-4" aria-label="Thao tác nhanh">
          <RouterLink v-for="action in studentActions" :key="action.to" :to="action.to"
            class="flex min-h-[64px] min-w-0 items-center gap-2 rounded-xl border p-2 text-xs font-bold transition hover:shadow-sm sm:p-3" :class="action.color">
            <svg aria-hidden="true" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" class="h-5 w-5 shrink-0"><path :d="WORKSPACE_ICONS[action.icon]" /></svg>
            <span class="break-words">{{ action.label }}</span>
          </RouterLink>
        </nav>
      </section>

      <!-- Teacher Main Panels: My Classes + Upcoming Schedule -->
      <div v-if="isTeacher" class="grid grid-cols-1 gap-4 lg:grid-cols-12">
        <!-- Lớp học của tôi -->
        <section id="classes" class="scroll-mt-20 space-y-3.5 rounded-2xl border border-slate-200 bg-white p-4 shadow-sm lg:col-span-7" aria-labelledby="dashboard-classes">
          <div class="flex flex-wrap items-center justify-between gap-2">
            <div class="flex items-center gap-2.5">
              <span class="grid h-8 w-8 shrink-0 place-items-center rounded-xl bg-blue-50 text-blue-600" aria-hidden="true">
                <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" class="h-5 w-5"><path :d="WORKSPACE_ICONS.users" /></svg>
              </span>
              <div>
                <h2 id="dashboard-classes" class="font-extrabold text-slate-900">Lớp học của tôi</h2>
                <p class="text-xs text-slate-500">Các lớp chủ nhiệm và lớp bạn tham gia giảng dạy</p>
              </div>
            </div>
            <RouterLink to="/teacher/classes" class="inline-flex min-h-[34px] items-center gap-1 rounded-full border border-slate-200 bg-white px-3 text-xs font-bold text-blue-700 hover:border-blue-200 hover:bg-blue-50">
              Xem tất cả →
            </RouterLink>
          </div>

          <div v-if="loading" class="space-y-3" role="status">
            <div v-for="n in 2" :key="n" class="h-32 animate-pulse rounded-2xl border border-slate-200 bg-slate-50" />
          </div>
          <div v-else-if="error" class="rounded-xl border border-red-100 bg-red-50/70 p-4 text-xs text-red-700">
            Không thể tải danh sách lớp học. Vui lòng thử lại.
          </div>
          <div v-else-if="!teacherClasses.length" class="flex flex-col items-center rounded-2xl border border-dashed border-slate-200 bg-slate-50/70 px-4 py-8 text-center">
            <span class="grid h-12 w-12 place-items-center rounded-2xl bg-blue-50 text-blue-600">
              <svg aria-hidden="true" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" class="h-6 w-6"><path :d="WORKSPACE_ICONS.classes" /></svg>
            </span>
            <h3 class="mt-3 text-sm font-bold text-slate-900">Chưa có lớp học nào đang hoạt động</h3>
            <p class="mt-1 text-xs text-slate-500">Tạo lớp để bắt đầu mời học sinh tham gia.</p>
            <RouterLink to="/teacher/classes" class="mt-4 inline-flex min-h-[40px] items-center rounded-xl bg-blue-600 px-4 text-xs font-bold text-white hover:bg-blue-700">
              + Tạo lớp
            </RouterLink>
          </div>
          <div v-else class="space-y-3">
            <article v-for="cls in teacherClasses" :key="cls.public_id"
              class="rounded-2xl border border-slate-200 bg-white p-3.5 transition hover:border-blue-300 hover:shadow-sm sm:p-4">
              <div class="flex items-start gap-3 sm:gap-3.5">
                <div class="grid h-16 w-16 shrink-0 place-items-center overflow-hidden rounded-xl bg-blue-50 text-blue-600 sm:h-20 sm:w-20">
                  <img v-if="cls.has_cover && !failedCovers[cls.public_id]"
                    :src="`/api/v1/classes/${encodeURIComponent(cls.public_id)}/cover`"
                    alt="" loading="lazy" class="h-full w-full object-cover"
                    @error="markCoverFailed(cls.public_id)" />
                  <svg v-else aria-hidden="true" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" class="h-8 w-8"><path :d="WORKSPACE_ICONS.classes" /></svg>
                </div>
                <div class="min-w-0 flex-1">
                  <div class="flex items-start justify-between gap-2">
                    <h3 class="min-w-0 break-words text-sm font-bold text-slate-900 sm:text-[15px]">
                      <RouterLink :to="`/teacher/classes/${cls.public_id}`" class="hover:text-blue-700">
                        {{ cls.name }}
                      </RouterLink>
                    </h3>
                    <span class="shrink-0 rounded-md bg-slate-100 px-2 py-0.5 font-mono text-[11px] font-semibold text-slate-600">{{ cls.class_code }}</span>
                  </div>
                  <div class="mt-1.5 flex flex-wrap items-center gap-1.5">
                    <span class="inline-flex items-center rounded-full border px-2.5 py-0.5 text-[11px] font-semibold" :class="classRoleMeta(cls).badgeClass">
                      {{ classRoleMeta(cls).label }}
                    </span>
                    <span v-if="cls.grade" class="inline-flex items-center rounded-full bg-sky-50 px-2 py-0.5 text-[11px] font-semibold text-sky-700">
                      {{ cls.grade }}
                    </span>
                    <span v-if="cls.subject" class="inline-flex items-center rounded-full bg-violet-50 px-2 py-0.5 text-[11px] font-semibold text-violet-700">
                      {{ cls.subject }}
                    </span>
                  </div>
                  <p class="mt-1.5 text-xs text-slate-500">
                    Chủ sở hữu: <strong class="font-semibold text-slate-800">{{ cls.is_owner ? 'Bạn' : cls.owner_name }}</strong>
                  </p>
                </div>
              </div>

              <div class="mt-3.5 flex flex-wrap items-center justify-between gap-3 border-t border-slate-100 pt-3">
                <div class="flex flex-wrap items-center gap-x-4 gap-y-2 text-xs text-slate-600">
                  <span class="inline-flex items-center gap-1.5">
                    <svg aria-hidden="true" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" class="h-4 w-4 text-slate-400"><path :d="WORKSPACE_ICONS.users" /></svg>
                    <span><strong class="font-bold text-slate-900">{{ cls.students_count }}</strong> Học sinh</span>
                  </span>
                  <span class="inline-flex items-center gap-1.5">
                    <svg aria-hidden="true" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" class="h-4 w-4 text-slate-400"><path :d="WORKSPACE_ICONS.schedule" /></svg>
                    <span v-if="cls.schedule_summary.length"><strong class="font-bold text-slate-900">{{ cls.schedule_summary.join(', ') }}</strong> Lịch học</span>
                    <span v-else class="text-slate-500">Chưa có lịch học</span>
                  </span>
                  <span class="inline-flex items-center gap-1.5">
                    <svg aria-hidden="true" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" class="h-4 w-4 text-slate-400"><path :d="WORKSPACE_ICONS.assignments" /></svg>
                    <span><strong class="font-bold text-slate-900">{{ cls.assignments_count }}</strong> Bài tập</span>
                  </span>
                </div>
                <RouterLink :to="`/teacher/classes/${cls.public_id}`"
                  class="inline-flex min-h-[40px] shrink-0 items-center gap-1.5 rounded-xl bg-blue-600 px-3.5 text-xs font-bold text-white shadow-sm transition hover:bg-blue-700">
                  <span>Vào lớp</span>
                  <svg aria-hidden="true" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" class="h-3.5 w-3.5"><path :d="WORKSPACE_ICONS.arrowRight" /></svg>
                </RouterLink>
              </div>
            </article>
          </div>
        </section>

        <!-- Lịch dạy sắp tới -->
        <section class="space-y-3.5 rounded-2xl border border-slate-200 bg-white p-4 shadow-sm lg:col-span-5" aria-labelledby="dashboard-schedule">
          <div class="flex flex-wrap items-center justify-between gap-2">
            <div class="flex items-center gap-2.5">
              <span class="grid h-8 w-8 shrink-0 place-items-center rounded-xl bg-blue-50 text-blue-600" aria-hidden="true">
                <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" class="h-5 w-5"><path :d="WORKSPACE_ICONS.schedule" /></svg>
              </span>
              <div>
                <h2 id="dashboard-schedule" class="font-extrabold text-slate-900">Lịch dạy sắp tới</h2>
                <p class="text-xs text-slate-500">Các buổi học trong 7 ngày tới</p>
              </div>
            </div>
            <RouterLink to="/teacher/classes" class="text-xs font-bold text-blue-700 hover:underline">Xem các lớp →</RouterLink>
          </div>

          <div v-if="loading" class="space-y-2.5" role="status">
            <div v-for="n in 3" :key="n" class="h-16 animate-pulse rounded-xl border border-slate-200 bg-slate-50" />
          </div>
          <div v-else-if="error" class="rounded-xl border border-red-100 bg-red-50/70 p-4 text-xs text-red-700">
            Không thể tải lịch dạy sắp tới.
          </div>
          <div v-else-if="!upcomingLessons.length" class="flex flex-col items-center rounded-2xl border border-dashed border-slate-200 bg-slate-50/70 px-4 py-8 text-center">
            <span class="grid h-12 w-12 place-items-center rounded-2xl bg-slate-100 text-slate-500">
              <svg aria-hidden="true" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" class="h-6 w-6"><path :d="WORKSPACE_ICONS.schedule" /></svg>
            </span>
            <h3 class="mt-3 text-sm font-bold text-slate-900">Chưa có lịch dạy trong 7 ngày tới</h3>
            <p class="mt-1 text-xs text-slate-500">Bạn có thể cập nhật lịch học trong thông tin lớp.</p>
            <RouterLink to="/teacher/classes" class="mt-4 inline-flex min-h-[40px] items-center rounded-xl border border-blue-200 bg-white px-4 text-xs font-bold text-blue-700 hover:bg-blue-50">
              Quản lý lớp học
            </RouterLink>
          </div>
          <div v-else class="space-y-2.5">
            <RouterLink v-for="lesson in upcomingLessons" :key="`${lesson.schedule_public_id}-${lesson.date}`"
              :to="`/teacher/classes/${lesson.class_public_id}`"
              class="flex items-center gap-3 rounded-xl border border-slate-200 bg-white p-3 transition hover:border-blue-300 hover:bg-blue-50/30">
              <time :datetime="lesson.starts_at" class="flex w-12 shrink-0 flex-col items-center justify-center rounded-xl bg-blue-50 py-1.5 text-center text-[11px] font-semibold text-blue-700">
                <strong class="text-xs font-extrabold">{{ formatDayBadge(lesson.day_of_week) }}</strong>
                <span class="tabular-nums">{{ formatShortDate(lesson.date) }}</span>
              </time>
              <div class="min-w-0 flex-1">
                <h3 class="truncate text-sm font-bold text-slate-900">{{ lesson.class_name }}</h3>
                <div class="mt-1 flex flex-wrap items-center gap-x-3 gap-y-0.5 text-xs text-slate-500">
                  <span class="inline-flex items-center gap-1 tabular-nums">
                    <svg aria-hidden="true" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" class="h-3.5 w-3.5"><path :d="WORKSPACE_ICONS.clock" /></svg>
                    {{ lesson.start_time }} – {{ lesson.end_time }}
                  </span>
                  <span v-if="lesson.room" class="inline-flex items-center gap-1 truncate">
                    <svg aria-hidden="true" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" class="h-3.5 w-3.5"><path :d="WORKSPACE_ICONS.pin" /></svg>
                    {{ lesson.room }}
                  </span>
                </div>
              </div>
              <span class="shrink-0 rounded-full px-2.5 py-1 text-[11px] font-bold"
                :class="lesson.status === 'ongoing' || lesson.status === 'today' ? 'bg-orange-50 text-orange-700' : 'bg-blue-50 text-blue-700'">
                {{ lessonStatusLabel(lesson) }}
              </span>
            </RouterLink>
          </div>
        </section>
      </div>

      <!-- Teacher Secondary Panels: Recent Quizzes & Recent Activities -->
      <div v-if="isTeacher && teacherDashboard" class="grid grid-cols-1 gap-4 lg:grid-cols-2">
        <section class="space-y-3 rounded-2xl border border-slate-200 bg-white p-4 shadow-sm" aria-labelledby="dashboard-recent-quizzes">
          <div class="flex flex-wrap items-center justify-between gap-2">
            <div class="flex items-center gap-2.5">
              <span class="grid h-8 w-8 shrink-0 place-items-center rounded-xl bg-teal-50 text-teal-600" aria-hidden="true">
                <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" class="h-5 w-5"><path :d="WORKSPACE_ICONS.quizzes" /></svg>
              </span>
              <div>
                <h2 id="dashboard-recent-quizzes" class="font-extrabold text-slate-900">Bài kiểm tra gần đây</h2>
                <p class="text-xs text-slate-500">Các đợt kiểm tra đang mở hoặc mới giao</p>
              </div>
            </div>
            <RouterLink to="/teacher/quizzes" class="text-xs font-bold text-blue-700 hover:underline">Quản lý Quiz →</RouterLink>
          </div>
          <div v-if="!recentQuizzes.length" class="rounded-xl bg-slate-50 px-4 py-6 text-center text-xs text-slate-500">
            <p>Chưa có bài kiểm tra nào được giao gần đây.</p>
            <RouterLink to="/teacher/quizzes" class="mt-3 inline-flex min-h-[38px] items-center rounded-xl bg-blue-600 px-3.5 text-xs font-bold text-white hover:bg-blue-700">
              Tạo kiểm tra mới
            </RouterLink>
          </div>
          <div v-else class="space-y-2.5">
            <article v-for="quiz in recentQuizzes" :key="quiz.public_id"
              class="flex flex-wrap items-center justify-between gap-2 rounded-xl border border-slate-200 p-3">
              <div class="min-w-0 flex-1">
                <span class="text-[11px] font-semibold text-blue-700">{{ quiz.class_name }}</span>
                <h3 class="truncate text-sm font-bold text-slate-900">{{ quiz.quiz_title }}</h3>
                <p class="mt-0.5 text-xs text-slate-500">
                  {{ quiz.duration_minutes ? `${quiz.duration_minutes} phút` : 'Tự do' }} · Đóng: {{ formatDateTime(quiz.close_at) }}
                </p>
              </div>
              <RouterLink :to="`/teacher/quizzes/${quiz.public_id}/analytics`"
                class="inline-flex min-h-[36px] shrink-0 items-center rounded-lg border border-slate-200 px-3 text-xs font-bold text-slate-700 hover:border-blue-200 hover:bg-blue-50 hover:text-blue-700">
                Thống kê →
              </RouterLink>
            </article>
          </div>
        </section>

        <section class="space-y-3 rounded-2xl border border-slate-200 bg-white p-4 shadow-sm" aria-labelledby="dashboard-activities">
          <div class="flex items-center gap-2.5">
            <span class="grid h-8 w-8 shrink-0 place-items-center rounded-xl bg-slate-100 text-slate-600" aria-hidden="true">
              <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" class="h-5 w-5"><path :d="WORKSPACE_ICONS.clock" /></svg>
            </span>
            <div>
              <h2 id="dashboard-activities" class="font-extrabold text-slate-900">Nhật ký hoạt động</h2>
              <p class="text-xs text-slate-500">Các thao tác gần đây trong hệ thống</p>
            </div>
          </div>
          <p v-if="!recentActivities.length" class="rounded-xl bg-slate-50 px-4 py-6 text-center text-xs text-slate-500">
            Chưa có hoạt động nào được ghi nhận.
          </p>
          <ol v-else class="space-y-2">
            <li v-for="(act, idx) in recentActivities" :key="`${act.action}-${idx}`"
              class="flex items-center justify-between gap-3 rounded-xl border border-slate-100 bg-slate-50/50 px-3 py-2 text-xs">
              <span class="flex min-w-0 items-center gap-2 font-medium text-slate-800">
                <span class="h-2 w-2 shrink-0 rounded-full bg-blue-500" aria-hidden="true" />
                <span class="truncate">{{ formatActivityLabel(act.action) }}</span>
              </span>
              <time v-if="act.created_at" :datetime="act.created_at" class="shrink-0 tabular-nums text-[11px] text-slate-500">
                {{ formatDateTime(act.created_at) }}
              </time>
            </li>
          </ol>
        </section>
      </div>

      <!-- Student Classes Section (preserved intact) -->
      <section v-if="!isTeacher" id="classes" class="scroll-mt-20 space-y-3 rounded-2xl border border-slate-200 bg-white p-4 shadow-sm" aria-labelledby="dashboard-classes">
        <div class="flex flex-wrap items-center justify-between gap-2">
          <h2 id="dashboard-classes" class="font-extrabold text-slate-900">Lớp học của em</h2>
          <RouterLink to="/student/account" class="text-xs font-bold text-emerald-700 hover:underline">Xem lịch sử kết quả →</RouterLink>
        </div>
        <p v-if="loading" role="status" class="text-sm text-slate-600">Đang tải danh sách lớp học…</p>
        <div v-else-if="error" class="space-y-2">
          <p role="alert" class="text-sm text-red-700">Không thể tải thông tin tổng quan.</p>
          <button type="button" class="min-h-[44px] rounded-xl bg-blue-50 px-4 text-sm font-bold text-blue-700" @click="load">Thử lại</button>
        </div>
        <p v-else-if="!studentClasses.length" class="rounded-xl bg-slate-50 p-4 text-sm text-slate-600">Chưa có lớp học nào.</p>
        <div v-else class="grid grid-cols-1 gap-3 sm:grid-cols-2 xl:grid-cols-3">
          <RouterLink v-for="cls in studentClasses" :key="cls.public_id"
            :to="`/student/classes/${cls.public_id}`"
            class="min-w-0 rounded-xl border border-slate-200 bg-white p-4 hover:border-blue-300 hover:shadow-sm">
            <div class="flex items-start justify-between gap-2">
              <h3 class="min-w-0 break-words font-bold text-slate-900">{{ cls.name }}</h3>
              <span class="shrink-0 rounded-md bg-blue-50 px-2 py-0.5 font-mono text-xs font-semibold text-blue-700">{{ cls.class_code }}</span>
            </div>
            <p class="mt-2 text-xs text-slate-600">{{ cls.subject || 'Chưa gắn môn' }} · {{ cls.grade || 'Lớp học' }}</p>
          </RouterLink>
        </div>
      </section>
    </div>
  </AppShell>
</template>

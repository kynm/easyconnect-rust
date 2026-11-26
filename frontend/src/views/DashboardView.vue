<script setup lang="ts">
import { computed, onMounted, onUnmounted, ref, watch } from 'vue'
import { useRouter } from 'vue-router'
import AppShell from '../components/AppShell.vue'
import { useAuthStore } from '../stores/auth'
import { apiRequest, type ClassItem } from '../services/api'
import { WORKSPACE_ICONS } from '../data/workspaceIcons'

interface DashboardPayload {
  role: string
  stats: Record<string, number>
}

const auth = useAuthStore()
const router = useRouter()
const classes = ref<ClassItem[]>([])
const dashboard = ref<DashboardPayload | null>(null)
const loading = ref(true)
const error = ref(false)
const isTeacher = computed(() => auth.user?.active_workspace_role === 'teacher')
let activeLoad: AbortController | null = null
const today = new Intl.DateTimeFormat('vi-VN', { dateStyle: 'full', timeZone: 'Asia/Ho_Chi_Minh' }).format(new Date())

const teacherMetrics = [
  { key: 'active_classes', label: 'Lớp đang dạy', icon: 'classes', color: 'bg-blue-50 text-blue-700' },
  { key: 'total_quizzes', label: 'Đề kiểm tra', icon: 'quizzes', color: 'bg-emerald-50 text-emerald-700' },
  { key: 'total_assignments', label: 'Bài tập', icon: 'assignments', color: 'bg-orange-50 text-orange-700' },
  { key: 'pending_join_requests', label: 'Lời mời chờ duyệt', icon: 'join', color: 'bg-violet-50 text-violet-700' }
] as const

const studentMetrics = [
  { key: 'enrolled_classes', label: 'Lớp học' },
  { key: 'submitted_assignments', label: 'Bài tập đã nộp' },
  { key: 'completed_quizzes', label: 'Bài kiểm tra đã làm' }
]

const teacherActions = [
  { to: '/teacher/classes', label: 'Tạo lớp', icon: 'classes', color: 'border-blue-100 bg-blue-50 text-blue-800' },
  { to: '/teacher/assignments', label: 'Tạo bài tập', icon: 'assignments', color: 'border-sky-100 bg-sky-50 text-sky-800' },
  { to: '/teacher/exam-import', label: 'Nhập đề Word/Excel', icon: 'import', color: 'border-blue-100 bg-blue-50 text-blue-800' },
  { to: '/teacher/questions', label: 'Ngân hàng câu hỏi', icon: 'questions', color: 'border-orange-100 bg-orange-50 text-orange-800' },
  { to: '/teacher/quizzes', label: 'Tạo Quiz', icon: 'quizzes', color: 'border-violet-100 bg-violet-50 text-violet-800' },
  { to: '/teacher/content', label: 'Kho học liệu', icon: 'content', color: 'border-rose-100 bg-rose-50 text-rose-800' }
] as const

const studentActions = [
  { to: '/student/dashboard#classes', label: 'Lớp học của em', icon: 'content', color: 'border-emerald-100 bg-emerald-50 text-emerald-800' },
  { to: '/student/assignments', label: 'Xem và nộp bài tập', icon: 'assignments', color: 'border-rose-100 bg-rose-50 text-rose-800' },
  { to: '/student/account', label: 'Lịch sử kiểm tra', icon: 'quizzes', color: 'border-indigo-100 bg-indigo-50 text-indigo-800' },
  { to: '/student/join-class', label: 'Tham gia lớp', icon: 'join', color: 'border-blue-100 bg-blue-50 text-blue-800' }
] as const

async function load() {
  activeLoad?.abort()
  const request = new AbortController()
  activeLoad = request
  loading.value = true
  error.value = false
  dashboard.value = null
  classes.value = []
  try {
    const [clsList, dashResult] = await Promise.all([
      apiRequest<ClassItem[]>('/api/v1/classes', { signal: request.signal }),
      apiRequest<DashboardPayload>('/api/v1/dashboard', { signal: request.signal })
    ])
    if (!request.signal.aborted) {
      classes.value = clsList
      dashboard.value = dashResult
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
      <section v-if="isTeacher" class="flex flex-wrap items-center justify-between gap-3 rounded-2xl border border-blue-200 bg-gradient-to-r from-blue-50 to-cyan-50 px-4 py-3 sm:gap-4 sm:p-5" aria-labelledby="teacher-greeting">
        <div class="flex min-w-0 items-center gap-3">
          <span class="grid h-10 w-10 shrink-0 place-items-center rounded-full bg-sky-200" aria-hidden="true">
            <svg class="h-6 w-6 text-sky-700" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round">
              <circle cx="12" cy="12" r="4" fill="#38bdf8" />
              <path d="M12 2v2m0 16v2M4.93 4.93l1.41 1.41m11.32 11.32l1.41 1.41M2 12h2m16 0h2M6.34 17.66l-1.41 1.41m14.14-14.14l-1.41 1.41" />
            </svg>
          </span>
          <div class="min-w-0">
            <h1 id="teacher-greeting" class="break-words text-lg font-extrabold text-slate-900 sm:text-2xl">Chào {{ auth.user?.name }}!</h1>
            <p class="mt-1 text-xs text-slate-600">Chúc bạn có một ngày giảng dạy hiệu quả!</p>
          </div>
        </div>
        <p class="flex items-center gap-2 pl-[52px] text-xs font-semibold text-blue-700 sm:pl-0">
          {{ today }}
        </p>
      </section>
      <section v-else class="rounded-2xl border border-[#d5ecdf] bg-gradient-to-r from-[#eafaf4] via-[#f0f9ff] to-[#e4f2fe] p-4 sm:rounded-3xl sm:p-6" aria-labelledby="student-greeting">
        <p class="text-xs font-semibold text-slate-600 sm:text-sm">Chào em,</p>
        <div class="mt-1 flex flex-wrap items-center gap-2.5">
          <h1 id="student-greeting" class="break-words text-xl font-extrabold tracking-tight text-[#172033] sm:text-3xl">{{ auth.user?.name }}!</h1>
          <span class="rounded-full border border-emerald-200 bg-emerald-50 px-2.5 py-0.5 text-xs font-bold text-emerald-800">Đang ở: Học sinh</span>
        </div>
        <div v-if="dashboard" class="mt-4 flex flex-wrap gap-2.5">
          <div v-for="metric in studentMetrics" :key="metric.key" class="rounded-xl border border-emerald-100 bg-white px-3.5 py-2 text-xs font-semibold text-slate-600">
            <strong class="mr-1 text-sm text-slate-900">{{ dashboard.stats[metric.key] }}</strong> {{ metric.label }}
          </div>
        </div>
      </section>

      <section v-if="isTeacher && dashboard" class="grid grid-cols-2 gap-2.5 xl:grid-cols-4" aria-label="Tổng quan giảng dạy">
        <article v-for="metric in teacherMetrics" :key="metric.key" class="flex min-h-[96px] min-w-0 items-start gap-2 rounded-2xl border border-slate-200 bg-white p-2.5 shadow-sm sm:items-center sm:gap-3 sm:p-3">
          <span class="grid h-8 w-8 shrink-0 place-items-center rounded-xl sm:h-9 sm:w-9" :class="metric.color">
            <svg aria-hidden="true" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" class="h-5 w-5"><path :d="WORKSPACE_ICONS[metric.icon]" /></svg>
          </span>
          <div class="min-w-0">
            <h2 class="break-words text-xs font-semibold text-slate-600">{{ metric.label }}</h2>
            <p class="mt-1 text-2xl font-extrabold tabular-nums text-slate-900">{{ dashboard.stats[metric.key] }}</p>
          </div>
        </article>
      </section>

      <section class="space-y-3 rounded-2xl border border-slate-200 bg-white p-3.5 shadow-sm sm:p-4" aria-labelledby="quick-actions-title">
        <div class="flex flex-wrap items-center justify-between gap-2">
          <div>
            <h2 id="quick-actions-title" class="font-extrabold text-slate-900">Thao tác nhanh</h2>
            <p v-if="isTeacher" class="text-xs text-slate-600">Các chức năng thường dùng trong giảng dạy</p>
          </div>
          <RouterLink v-if="isTeacher" to="/teacher/classes" class="rounded-full bg-blue-50 px-3 py-2 text-xs font-bold text-blue-700 hover:bg-blue-100">Xem tất cả →</RouterLink>
        </div>
        <nav class="grid grid-cols-2 gap-2 sm:grid-cols-3" :class="isTeacher ? 'xl:grid-cols-6' : 'lg:grid-cols-4'" aria-label="Thao tác nhanh">
          <RouterLink v-for="action in isTeacher ? teacherActions : studentActions" :key="action.to" :to="action.to"
            class="flex min-h-[64px] min-w-0 items-center gap-2 rounded-xl border p-2 text-xs font-bold transition hover:shadow-sm sm:p-3" :class="action.color">
            <svg aria-hidden="true" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" class="h-5 w-5 shrink-0"><path :d="WORKSPACE_ICONS[action.icon]" /></svg>
            <span class="break-words">{{ action.label }}</span>
          </RouterLink>
        </nav>
      </section>

      <section id="classes" class="scroll-mt-20 space-y-3 rounded-2xl border border-slate-200 bg-white p-4 shadow-sm" aria-labelledby="dashboard-classes">
        <div class="flex flex-wrap items-center justify-between gap-2">
          <h2 id="dashboard-classes" class="font-extrabold text-slate-900">{{ isTeacher ? 'Lớp học của tôi' : 'Lớp học của em' }}</h2>
          <RouterLink v-if="isTeacher" to="/teacher/classes" class="text-xs font-bold text-blue-700 hover:underline">Xem tất cả →</RouterLink>
          <RouterLink v-else to="/student/account" class="text-xs font-bold text-emerald-700 hover:underline">Xem lịch sử kết quả →</RouterLink>
        </div>
        <p v-if="loading" role="status" class="text-sm text-slate-600">Đang tải danh sách lớp học…</p>
        <div v-else-if="error" class="space-y-2">
          <p role="alert" class="text-sm text-red-700">Không thể tải thông tin tổng quan.</p>
          <button type="button" class="min-h-[44px] rounded-xl bg-blue-50 px-4 text-sm font-bold text-blue-700" @click="load">Thử lại</button>
        </div>
        <p v-else-if="!classes.length" class="rounded-xl bg-slate-50 p-4 text-sm text-slate-600">Chưa có lớp học nào.</p>
        <div v-else class="grid grid-cols-1 gap-3 sm:grid-cols-2 xl:grid-cols-3">
          <RouterLink v-for="cls in classes" :key="cls.public_id"
            :to="`/${isTeacher ? 'teacher' : 'student'}/classes/${cls.public_id}`"
            class="min-w-0 rounded-xl border border-slate-200 bg-white p-4 hover:border-blue-300 hover:shadow-sm">
            <div class="flex items-start justify-between gap-2">
              <h3 class="min-w-0 break-words font-bold text-slate-900">{{ cls.name }}</h3>
              <span class="shrink-0 rounded-md bg-blue-50 px-2 py-0.5 font-mono text-xs font-semibold text-blue-700">{{ cls.class_code }}</span>
            </div>
            <p class="mt-2 text-xs text-slate-600">{{ cls.subject || 'Chưa gắn môn' }} · {{ cls.status }} · {{ cls.member_role }}</p>
          </RouterLink>
        </div>
      </section>
    </div>
  </AppShell>
</template>

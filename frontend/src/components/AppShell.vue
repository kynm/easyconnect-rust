<script setup lang="ts">
import { computed, onMounted, onUnmounted, ref, watch } from 'vue'
import { WORKSPACE_ICONS } from '../data/workspaceIcons'
import { useRoute, useRouter } from 'vue-router'
import { useAuthStore } from '../stores/auth'
import { apiRequest, type NotificationItem, type SubscriptionSummary } from '../services/api'
import { disableWebPush, enableWebPush, getPushSettings } from '../services/webPush'

const props = withDefaults(
  defineProps<{
    section?: 'teacher' | 'student' | 'admin'
  }>(),
  { section: undefined }
)

const auth = useAuthStore()
const route = useRoute()
const router = useRouter()

const collapsed = ref(true)
const sidebarHovered = ref(false)
const mobileMenuOpen = ref(false)
const notifOpen = ref(false)
const notifs = ref<NotificationItem[]>([])
const pushAvailable = ref(false)
const pushRegistered = ref(false)
const pushBusy = ref(false)
const pushError = ref('')
const teacherQuota = ref<SubscriptionSummary | null>(null)
let quotaRequest: AbortController | null = null

const quotaPercent = computed(() => {
  const q = teacherQuota.value
  if (!q) return 0
  if (q.max_active_classes == null || q.max_active_classes <= 0) return 100
  return Math.min(100, Math.round((q.active_classes_count / q.max_active_classes) * 100))
})

const quotaReached = computed(() => {
  const q = teacherQuota.value
  return q != null && q.max_active_classes != null && q.active_classes_count >= q.max_active_classes
})

async function loadTeacherQuota() {
  quotaRequest?.abort()
  if (activeSection.value !== 'teacher' || !auth.user) {
    teacherQuota.value = null
    return
  }
  const controller = new AbortController()
  quotaRequest = controller
  try {
    const summary = await apiRequest<SubscriptionSummary>('/api/v1/subscription', { signal: controller.signal })
    if (!controller.signal.aborted) teacherQuota.value = summary
  } catch {
    if (!controller.signal.aborted) teacherQuota.value = null
  }
}

const activeSection = computed<'teacher' | 'student' | 'admin'>(() => {
  if (props.section) return props.section
  if (route.path.startsWith('/admin')) return 'admin'
  if (auth.user?.active_workspace_role === 'teacher' || route.path.startsWith('/teacher')) {
    return 'teacher'
  }
  return 'student'
})

interface NavigationItem {
  to: string
  label: string
  short: string
  icon?: keyof typeof WORKSPACE_ICONS
  group?: string
}

const navItems = computed<NavigationItem[]>(() => {
  if (activeSection.value === 'admin') {
    return [
      { to: '/admin/dashboard', label: 'Tổng quan', short: 'Tổng quan' },
      { to: '/admin/teachers', label: 'Giáo viên', short: 'Giáo viên' },
      { to: '/admin/tenants', label: 'Tên miền & Trung tâm', short: 'Tenant' },
      { to: '/admin/plans', label: 'Gói cước', short: 'Gói' },
      { to: '/admin/subscriptions', label: 'Đăng ký', short: 'Đăng ký' },
      { to: '/admin/orders', label: 'Đơn hàng', short: 'Đơn' },
      { to: '/admin/payments', label: 'Thanh toán', short: 'Thu' },
      { to: '/admin/revenue', label: 'Doanh thu', short: 'D.Thu' },
      { to: '/admin/analytics', label: 'Thống kê', short: 'Phân tích' },
      { to: '/admin/notifications', label: 'Gửi thông báo', short: 'T.Báo' },
      { to: '/admin/audit-logs', label: 'Nhật ký hệ thống', short: 'Audit' },
      { to: '/admin/administrators', label: 'Quản trị viên', short: 'Admin' },
      { to: '/admin/system/deployment', label: 'Triển khai', short: 'Deploy' }
    ]
  }
  if (activeSection.value === 'teacher') {
    return [
      { to: '/teacher/dashboard', label: 'Dashboard', short: 'Trang chủ', icon: 'dashboard', group: 'Giảng dạy' },
      { to: '/teacher/classes', label: 'Lớp học', short: 'Lớp học', icon: 'classes' },
      { to: '/teacher/content', label: 'Kho học liệu', short: 'Học liệu', icon: 'content' },
      { to: '/teacher/assignments', label: 'Bài tập & Chấm bài', short: 'Bài tập', icon: 'assignments' },
      { to: '/teacher/questions', label: 'Ngân hàng câu hỏi', short: 'Câu hỏi', icon: 'questions', group: 'Kiểm tra & Đánh giá' },
      { to: '/teacher/exam-import', label: 'Nhập đề từ Word/Excel', short: 'Nhập đề', icon: 'import' },
      { to: '/teacher/quizzes', label: 'Đề kiểm tra & Kết quả', short: 'Đề thi', icon: 'quizzes' },
      { to: '/teacher/subscription', label: 'Gói dịch vụ & Quota', short: 'Gói', icon: 'subscription', group: 'Gói cước & Tài khoản' },
      { to: '/teacher/connect-google-drive', label: 'Google Drive', short: 'Drive', icon: 'folder' },
      { to: '/teacher/settings', label: 'Cài đặt & Kết nối', short: 'Cài đặt', icon: 'settings' },
      { to: '/huong-dan-cai-dat', label: 'Cài đặt lên điện thoại', short: 'Cài ứng dụng', icon: 'install' }
    ]
  }
  return [
    { to: '/student/dashboard', label: 'Trang chủ', short: 'Trang chủ', icon: 'dashboard' },
    { to: '/student/dashboard#classes', label: 'Lớp học của tôi', short: 'Lớp học', icon: 'content' },
    { to: '/student/join-class', label: 'Vào lớp bằng mã', short: 'Vào lớp', icon: 'join' },
    { to: '/student/assignments', label: 'Bài tập & Kết quả', short: 'Bài tập', icon: 'assignments' },
    { to: '/student/account', label: 'Hồ sơ & Thành tích', short: 'Tài khoản', icon: 'account' },
    { to: '/account/security', label: 'Bảo mật tài khoản', short: 'Bảo mật', icon: 'settings' }
  ]
})

const mobileBottomNav = computed(() => {
  if (activeSection.value === 'student') {
    return navItems.value.filter(item => item.to !== '/account/security' && item.to !== '/student/assignments')
  }
  return navItems.value.slice(0, 4)
})
const teacherCollapsed = computed(() => activeSection.value === 'teacher' && collapsed.value)
const narrowSidebar = computed(() => teacherCollapsed.value && !sidebarHovered.value)
const pageTitle = computed(() => navItems.value.find(item => item.to === route.path)?.label ?? 'EasyConnect')
const dashboardPath = computed(() => `/${activeSection.value}/dashboard`)
const userInitial = computed(() => auth.user?.name.trim().slice(0, 1).toLocaleUpperCase('vi') || 'E')

function isActive(target: string) {
  if (target === '/student/dashboard#classes') {
    return route.path === '/student/dashboard' && route.hash === '#classes'
  }
  if (target === '/student/dashboard' && route.hash === '#classes') return false
  return route.path === target || route.path.startsWith(target + '/')
}

function sidebarPreferenceKey() {
  return auth.user ? `ec_teacher_sidebar_collapsed_${auth.user.public_id}` : null
}

watch(() => auth.user?.public_id, () => {
  const key = sidebarPreferenceKey()
  if (!key) return
  try {
    collapsed.value = window.localStorage.getItem(key) !== 'false'
  } catch {
    collapsed.value = true
  }
}, { immediate: true })

function toggleSidebar() {
  collapsed.value = !collapsed.value
  sidebarHovered.value = false
  const key = sidebarPreferenceKey()
  if (key) {
    try {
      window.localStorage.setItem(key, String(collapsed.value))
    } catch {
      // Keep the in-memory preference when browser storage is unavailable.
    }
  }
}

function onSidebarShortcut(event: KeyboardEvent) {
  if (activeSection.value !== 'teacher' || !event.ctrlKey || event.altKey || event.shiftKey ||
      event.key.toLowerCase() !== 'b' || !window.matchMedia('(min-width: 1024px)').matches ||
      (event.target instanceof Element && event.target.closest('input, textarea, select, [contenteditable]'))) return
  event.preventDefault()
  toggleSidebar()
}

watch(() => route.fullPath, () => {
  mobileMenuOpen.value = false
  notifOpen.value = false
  sidebarHovered.value = false
})

onMounted(async () => {
  window.addEventListener('keydown', onSidebarShortcut)
  if (!auth.loaded) {
    await auth.fetchSession()
  }
})

watch(() => [activeSection.value, auth.user?.public_id, auth.user?.active_workspace_public_id], () => {
  void loadTeacherQuota()
}, { immediate: true })

onUnmounted(() => {
  window.removeEventListener('keydown', onSidebarShortcut)
  quotaRequest?.abort()
})

async function openNotifs() {
  notifOpen.value = !notifOpen.value
  if (notifOpen.value) {
    pushError.value = ''
    const userId = auth.user?.public_id
    const [notifications, push] = await Promise.all([
      apiRequest<NotificationItem[]>('/api/v1/notifications').catch(() => []),
      userId ? getPushSettings(userId).catch(() => null) : null,
    ])
    notifs.value = notifications
    pushAvailable.value = push?.available ?? false
    pushRegistered.value = push?.registered ?? false
  }
}

async function togglePush() {
  const userId = auth.user?.public_id
  if (!userId || pushBusy.value) return
  pushBusy.value = true
  pushError.value = ''
  try {
    if (pushRegistered.value) await disableWebPush(userId)
    else await enableWebPush(userId)
    pushRegistered.value = !pushRegistered.value
  } catch (error) {
    pushError.value = error instanceof Error ? error.message : 'Không thể cập nhật thông báo trình duyệt.'
  } finally {
    pushBusy.value = false
  }
}

async function markAllRead() {
  await apiRequest('/api/v1/notifications/read-all', { method: 'POST', body: '{}' }).catch(() => {})
  auth.unreadCount = 0
  notifs.value = notifs.value.map((n) => ({ ...n, read_at: n.read_at || new Date().toISOString() }))
}

async function onWorkspaceChange(e: Event) {
  const pub = (e.target as HTMLSelectElement).value
  if (!pub) return
  const updated = await auth.switchWorkspace(pub)
  const target = updated.active_workspace_role === 'teacher' ? '/teacher/dashboard' : '/student/dashboard'
  await router.push(target)
}

async function onLogout() {
  if (auth.user?.public_id) await disableWebPush(auth.user.public_id).catch(() => {})
  await auth.logout()
  await router.push('/login')
}
</script>

<template>
  <div class="ec-public-copy min-h-screen bg-[#F6F9FC] text-slate-900 lg:flex" :class="{ 'ec-student-shell': activeSection === 'student' }">
    <a href="#ec-main" class="sr-only focus:not-sr-only focus:fixed focus:left-2 focus:top-2 focus:z-50 focus:rounded-lg focus:bg-white focus:p-3">Đến nội dung chính</a>
    <div class="hidden shrink-0 lg:block" :class="teacherCollapsed ? 'w-[68px]' : activeSection === 'teacher' ? 'w-64' : 'w-60'" aria-hidden="true" />
    <aside
      id="workspace-sidebar"
      class="fixed inset-y-0 left-0 z-40 hidden flex-col border-r border-slate-200 bg-white transition-[width] duration-200 motion-reduce:transition-none lg:flex"
      :class="narrowSidebar ? 'w-[68px]' : activeSection === 'teacher' ? ['w-64', { 'shadow-2xl': teacherCollapsed }] : 'w-60'"
      @mouseenter="sidebarHovered = true"
      @mouseleave="sidebarHovered = false"
    >
      <div class="flex h-16 shrink-0 items-center border-b border-slate-100" :class="narrowSidebar ? 'justify-center' : 'px-5'">
        <RouterLink :to="dashboardPath" class="flex min-w-0 items-center gap-3" aria-label="EasyConnect – Trang chủ">
          <img src="/images/logo-ui.webp" alt="" class="h-8 w-8 shrink-0 object-contain" />
          <div v-if="!narrowSidebar" class="min-w-0">
            <p class="truncate font-extrabold leading-tight tracking-tight text-slate-900">EasyConnect</p>
            <p v-if="activeSection !== 'admin'" class="text-[9px] font-black uppercase tracking-wider" :class="activeSection === 'student' ? 'text-emerald-700' : 'text-blue-700'">
              {{ activeSection === 'student' ? 'Student Portal' : 'Teacher Workspace' }}
            </p>
          </div>
        </RouterLink>
      </div>
      <nav aria-label="Điều hướng không gian" class="flex-1 space-y-1 overflow-x-hidden overflow-y-auto py-4" :class="narrowSidebar ? 'px-2' : 'px-3.5'">
        <template v-for="item in navItems" :key="item.to">
          <p v-if="item.group && !narrowSidebar" class="px-3 pb-2 pt-3 text-[11px] font-bold uppercase tracking-wider text-slate-500">{{ item.group }}</p>
          <RouterLink :to="item.to" :title="narrowSidebar ? item.label : undefined" :aria-label="item.label"
            class="workspace-link flex min-h-[44px] items-center gap-3 rounded-xl px-3 text-sm font-semibold transition hover:bg-slate-50"
            :class="[{ 'is-active': isActive(item.to) }, narrowSidebar ? 'justify-center px-0' : 'text-slate-600']">
            <svg v-if="item.icon" aria-hidden="true" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" class="workspace-icon h-5 w-5 shrink-0">
              <path :d="WORKSPACE_ICONS[item.icon]" />
            </svg>
            <span v-if="!narrowSidebar" class="truncate">{{ item.label }}</span>
          </RouterLink>
        </template>
        <div v-if="activeSection === 'teacher'" class="pt-2">
          <button
            type="button"
            :title="teacherCollapsed ? 'Mở rộng menu (Ctrl+B)' : 'Thu gọn menu (Ctrl+B)'"
            :aria-label="teacherCollapsed ? 'Mở rộng thanh điều hướng' : 'Thu gọn thanh điều hướng'"
            class="flex min-h-[40px] w-full items-center gap-3 rounded-xl px-3 text-xs font-semibold text-slate-500 transition hover:bg-slate-100 hover:text-blue-700"
            :class="narrowSidebar ? 'justify-center px-0' : ''"
            @click="toggleSidebar"
          >
            <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" class="h-5 w-5 shrink-0" aria-hidden="true">
              <rect x="3" y="3" width="18" height="18" rx="2" />
              <path :d="teacherCollapsed ? 'M9 3v18m5-12 3 3-3 3' : 'M9 3v18m7-12-3 3 3 3'" />
            </svg>
            <span v-if="!narrowSidebar" class="truncate">{{ teacherCollapsed ? 'Mở rộng menu' : 'Thu gọn menu' }}</span>
          </button>
        </div>
      </nav>
      <div v-if="activeSection === 'teacher' && teacherQuota" class="shrink-0" :class="narrowSidebar ? 'p-2 flex justify-center' : 'px-3 pb-3'">
        <div v-if="!narrowSidebar" class="rounded-2xl border border-slate-200 bg-gradient-to-br from-slate-50 to-blue-50/50 p-3.5">
          <div class="mb-2 flex items-center justify-between text-xs font-semibold">
            <span class="text-slate-700">Lớp đang hoạt động</span>
            <span class="font-bold tabular-nums" :class="quotaReached ? 'text-amber-600' : 'text-blue-700'">
              {{ teacherQuota.active_classes_count }} / {{ teacherQuota.max_active_classes ?? '∞' }}
            </span>
          </div>
          <div class="h-2 w-full overflow-hidden rounded-full bg-slate-200" role="progressbar" aria-label="Hạn mức lớp đang sử dụng" aria-valuemin="0" aria-valuemax="100" :aria-valuenow="quotaPercent">
            <div class="h-full rounded-full transition-all duration-300" :class="teacherQuota.max_active_classes == null ? 'bg-emerald-500' : quotaReached ? 'bg-amber-500' : 'bg-blue-600'" :style="{ width: `${quotaPercent}%` }" />
          </div>
          <div class="mt-2.5 flex items-center justify-between gap-2">
            <span class="truncate text-[10px] font-bold uppercase text-slate-500">Gói {{ teacherQuota.package_name }}</span>
            <RouterLink to="/teacher/subscription" class="shrink-0 text-[11px] font-bold text-blue-600 hover:text-blue-700">
              {{ teacherQuota.package_code !== 'UNLIMITED' ? 'Nâng cấp →' : 'Quản lý' }}
            </RouterLink>
          </div>
        </div>
        <RouterLink v-else to="/teacher/subscription"
          :title="`Hạn mức: ${teacherQuota.active_classes_count}/${teacherQuota.max_active_classes ?? '∞'} lớp (${teacherQuota.package_name})`"
          aria-label="Thông tin gói cước và hạn mức lớp"
          class="flex h-11 w-11 flex-col items-center justify-center rounded-xl border text-[10px] font-black transition"
          :class="quotaReached ? 'border-amber-200 bg-amber-50 text-amber-700 hover:bg-amber-100' : 'border-blue-100 bg-blue-50 text-blue-700 hover:bg-blue-100'">
          <svg aria-hidden="true" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" class="h-4 w-4"><path :d="WORKSPACE_ICONS.subscription" /></svg>
          <span class="mt-0.5 leading-none tabular-nums">{{ teacherQuota.active_classes_count }}/{{ teacherQuota.max_active_classes ?? '∞' }}</span>
        </RouterLink>
      </div>
      <div class="border-t border-slate-100 px-3.5 py-2">
        <RouterLink to="/account/security" class="flex min-h-[44px] items-center gap-2 rounded-xl px-2 text-xs font-semibold hover:bg-slate-100" :class="{ 'justify-center': narrowSidebar }" aria-label="Bảo mật và khôi phục tài khoản">
          <span class="grid h-7 w-7 shrink-0 place-items-center rounded-full bg-blue-100 font-bold text-blue-700" aria-hidden="true">{{ userInitial }}</span>
          <div v-if="!narrowSidebar" class="min-w-0">
            <p class="truncate font-bold text-slate-900">{{ auth.user?.name || 'Bảo mật & Khôi phục' }}</p>
            <p v-if="auth.user?.email" class="truncate text-[11px] font-normal text-slate-500">{{ auth.user.email }}</p>
          </div>
        </RouterLink>
      </div>
    </aside>

    <!-- Main Content Column -->
    <div class="flex min-w-0 flex-1 flex-col pb-[calc(5rem+env(safe-area-inset-bottom))] lg:pb-0">
      <header class="sticky top-0 z-30 border-b border-slate-200 bg-white/95 backdrop-blur">
        <div class="flex min-h-14 items-center justify-between gap-2 px-3 pt-[env(safe-area-inset-top)] sm:min-h-16 sm:px-6 lg:px-8">
          <div class="flex min-w-0 items-center gap-2">
            <button v-if="activeSection === 'teacher'" type="button" aria-controls="workspace-sidebar" :aria-expanded="!teacherCollapsed"
              :aria-label="teacherCollapsed ? 'Mở rộng thanh điều hướng' : 'Thu gọn thanh điều hướng'"
              :title="teacherCollapsed ? 'Mở rộng menu (Ctrl+B)' : 'Thu gọn menu (Ctrl+B)'"
              class="hidden h-10 w-10 shrink-0 place-items-center rounded-xl text-slate-500 hover:bg-slate-100 focus-visible:ring-2 focus-visible:ring-blue-600 lg:grid" @click="toggleSidebar">
              <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" class="h-5 w-5" aria-hidden="true">
                <rect x="3" y="3" width="18" height="18" rx="2" />
                <path :d="teacherCollapsed ? 'M9 3v18m5-12 3 3-3 3' : 'M9 3v18m7-12-3 3 3 3'" />
              </svg>
            </button>
            <RouterLink :to="dashboardPath" class="flex shrink-0 items-center lg:hidden" aria-label="EasyConnect – Trang chủ">
              <img src="/images/logo-ui.webp" alt="" class="h-7 w-7 object-contain" />
            </RouterLink>
            <p class="truncate text-xs font-bold tracking-tight text-slate-900 sm:text-base">{{ pageTitle }}</p>
          </div>

          <label v-if="auth.workspaces.length > 0 && activeSection !== 'admin'" class="ml-auto flex min-w-0 items-center text-xs text-slate-500">
            <span class="sr-only">Không gian làm việc</span>
            <select :value="auth.user?.active_workspace_public_id || ''" class="min-h-[36px] w-20 max-w-44 truncate rounded-xl border border-slate-200 bg-slate-50 px-2 text-xs font-semibold text-slate-800 sm:w-auto" @change="onWorkspaceChange">
              <option v-for="ws in auth.workspaces" :key="`${ws.public_id}-${ws.role}`" :value="ws.public_id">{{ ws.name }} ({{ ws.role }})</option>
            </select>
          </label>

          <div class="relative flex shrink-0 items-center gap-2">
            <button
              type="button"
              class="relative inline-flex min-h-[40px] min-w-[40px] items-center justify-center rounded-xl text-xs font-semibold text-slate-700 hover:bg-slate-50 lg:min-h-[44px]"
              aria-label="Thông báo" aria-controls="workspace-notifications" :aria-expanded="notifOpen"
              @click="openNotifs"
            >
              <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" class="h-5 w-5" aria-hidden="true">
                <path d="M18 8a6 6 0 0 0-12 0c0 7-3 7-3 9h18c0-2-3-2-3-9m-8 12a2 2 0 0 0 4 0" />
              </svg>
              <span
                v-if="auth.unreadCount > 0"
                class="absolute -right-1 -top-1 inline-flex h-5 min-w-[20px] items-center justify-center rounded-full bg-blue-600 px-1.5 text-[11px] font-bold text-white"
              >
                {{ auth.unreadCount }}
              </span>
            </button>

            <div
              v-if="notifOpen" id="workspace-notifications"
              class="absolute right-0 top-14 z-50 w-80 max-w-[90vw] rounded-2xl border border-slate-200 bg-white p-4 shadow-xl"
            >
              <div class="mb-2 flex items-center justify-between">
                <span class="text-sm font-bold text-slate-900">Thông báo</span>
                <button type="button" class="text-xs font-semibold text-blue-600 hover:underline" @click="markAllRead">
                  Đọc tất cả
                </button>
              </div>
              <button v-if="pushAvailable || pushRegistered" type="button" :disabled="pushBusy"
                class="mb-2 min-h-[44px] rounded-lg border px-3 text-xs font-semibold disabled:opacity-50" @click="togglePush">
                {{ pushRegistered ? 'Tắt thông báo trên thiết bị này' : 'Bật thông báo trên thiết bị này' }}
              </button>
              <p v-if="pushError" role="alert" class="mb-2 text-xs text-red-700">{{ pushError }}</p>
              <div v-if="notifs.length === 0" class="py-4 text-center text-xs text-slate-500">
                Chưa có thông báo mới.
              </div>
              <ul v-else class="max-h-72 space-y-2 overflow-y-auto">
                <li
                  v-for="n in notifs"
                  :key="n.public_id"
                  class="rounded-xl border border-slate-100 p-2.5 text-xs"
                  :class="n.read_at ? 'bg-white text-slate-600' : 'bg-blue-50/60 text-slate-900'"
                >
                  <p class="font-bold">{{ n.title }}</p>
                  <p class="mt-0.5 line-clamp-2">{{ n.body }}</p>
                </li>
              </ul>
            </div>

            <router-link
              to="/account/security"
              class="hidden max-w-[140px] truncate text-sm font-medium text-slate-700 hover:text-blue-600 sm:inline"
            >
              {{ auth.user?.name }}
            </router-link>
            <button
              type="button"
              class="hidden min-h-[44px] whitespace-nowrap rounded-xl border border-slate-200 px-3 text-xs font-semibold text-slate-700 hover:bg-slate-100 lg:inline-flex lg:items-center"
              @click="onLogout"
            >
              Đăng xuất
            </button>
            <button type="button" aria-label="Mở menu tùy chọn" aria-controls="workspace-mobile-menu"
              :aria-expanded="mobileMenuOpen" class="grid h-10 w-10 shrink-0 place-items-center rounded-full bg-blue-50 text-sm font-bold text-blue-700 lg:hidden"
              @click="mobileMenuOpen = !mobileMenuOpen" @keydown.esc="mobileMenuOpen = false">
              {{ userInitial }}
            </button>
          </div>
        </div>
      </header>

      <main id="ec-main" tabindex="-1" class="mx-auto w-full max-w-7xl flex-1 px-3 py-4 sm:px-6 sm:py-6 lg:px-8">
        <slot />
      </main>
    </div>

    <nav v-show="mobileMenuOpen" id="workspace-mobile-menu" aria-label="Tất cả chức năng"
      class="fixed inset-x-0 bottom-[calc(3.75rem+env(safe-area-inset-bottom))] z-40 max-h-[60dvh] overflow-y-auto rounded-t-2xl border bg-white p-3 shadow-xl lg:hidden"
      @keydown.esc="mobileMenuOpen = false">
      <router-link v-for="item in navItems" :key="item.to" :to="item.to"
        class="workspace-link flex min-h-[44px] items-center gap-3 rounded-lg px-3 text-sm font-medium hover:bg-blue-50"
        :class="{ 'is-active': isActive(item.to) }" @click="mobileMenuOpen = false">
        <svg v-if="item.icon" aria-hidden="true" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" class="h-5 w-5 shrink-0"><path :d="WORKSPACE_ICONS[item.icon]" /></svg>
        {{ item.label }}
      </router-link>
      <button type="button" class="mt-2 flex min-h-[44px] w-full items-center rounded-lg border-t border-slate-100 px-3 text-left text-sm font-semibold text-red-700 hover:bg-red-50" @click="onLogout">Đăng xuất</button>
    </nav>
    <nav aria-label="Điều hướng nhanh" class="fixed inset-x-0 bottom-0 z-40 grid border-t border-slate-200/90 bg-white/95 px-1 pb-[env(safe-area-inset-bottom)] pt-1.5 shadow-[0_-4px_16px_rgba(0,0,0,0.04)] backdrop-blur-md lg:hidden" :class="activeSection === 'student' ? 'grid-cols-4' : 'grid-cols-5'">
      <router-link
        v-for="item in mobileBottomNav"
        :key="item.to"
        :to="item.to"
        class="flex min-h-[52px] flex-col items-center justify-center px-1 text-[11px] font-semibold"
        :class="isActive(item.to) ? 'workspace-mobile-active font-bold' : 'text-slate-500'"
        @click="mobileMenuOpen = false"
      >
        <svg v-if="item.icon" aria-hidden="true" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" class="h-5 w-5 shrink-0"><path :d="WORKSPACE_ICONS[item.icon]" /></svg>
        <span class="mt-0.5 truncate">{{ item.short }}</span>
      </router-link>
      <button v-if="activeSection !== 'student'" type="button" aria-controls="workspace-mobile-menu"
        :aria-expanded="mobileMenuOpen" class="flex min-h-[52px] flex-col items-center justify-center gap-0.5 px-1 text-[11px] font-semibold text-slate-700"
        @click="mobileMenuOpen = !mobileMenuOpen" @keydown.esc="mobileMenuOpen = false">
          <span class="grid h-6 w-6 place-items-center rounded-full bg-slate-100 text-xs font-bold text-slate-700" aria-hidden="true">{{ userInitial }}</span>
          {{ mobileMenuOpen ? 'Đóng' : activeSection === 'teacher' ? 'Cá nhân' : 'Thêm' }}
      </button>
    </nav>
  </div>
</template>

<style scoped>
.workspace-link {
  --workspace-active-bg: #eff6ff;
  --workspace-active-text: #1d4ed8;
}
.workspace-icon { color: #64748b; }
.workspace-link.is-active { background: var(--workspace-active-bg); color: var(--workspace-active-text); }
.workspace-link.is-active .workspace-icon { color: currentColor; }
.workspace-mobile-active { color: #1d4ed8; }
.ec-student-shell .workspace-link {
  --workspace-active-bg: #edfaf5;
  --workspace-active-text: #087654;
}
.ec-student-shell .workspace-mobile-active { color: #087654; }
</style>

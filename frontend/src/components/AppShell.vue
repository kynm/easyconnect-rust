<script setup lang="ts">
import { computed, onMounted, ref } from 'vue'
import { useRoute, useRouter } from 'vue-router'
import { useAuthStore } from '../stores/auth'
import { apiRequest, type NotificationItem } from '../services/api'

const props = withDefaults(
  defineProps<{
    section?: 'teacher' | 'student' | 'admin'
  }>(),
  { section: undefined }
)

const auth = useAuthStore()
const route = useRoute()
const router = useRouter()

const collapsed = ref(false)
const mobileMenuOpen = ref(false)
const notifOpen = ref(false)
const notifs = ref<NotificationItem[]>([])

const activeSection = computed<'teacher' | 'student' | 'admin'>(() => {
  if (props.section) return props.section
  if (route.path.startsWith('/admin')) return 'admin'
  if (auth.user?.active_workspace_role === 'teacher' || route.path.startsWith('/teacher')) {
    return 'teacher'
  }
  return 'student'
})

const navItems = computed(() => {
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
      { to: '/teacher/dashboard', label: 'Dashboard', short: 'Tổng quan' },
      { to: '/teacher/classes', label: 'Lớp học', short: 'Lớp học' },
      { to: '/teacher/content', label: 'Kho học liệu', short: 'Học liệu' },
      { to: '/teacher/assignments', label: 'Bài tập & Chấm bài', short: 'Bài tập' },
      { to: '/teacher/questions', label: 'Ngân hàng câu hỏi', short: 'Câu hỏi' },
      { to: '/teacher/exam-import', label: 'Nhập đề từ Word/Excel', short: 'Nhập đề' },
      { to: '/teacher/quizzes', label: 'Đề kiểm tra & Kết quả', short: 'Đề thi' },
      { to: '/teacher/connect-google-drive', label: 'Google Drive', short: 'Drive' },
      { to: '/teacher/subscription', label: 'Gói dịch vụ & Quota', short: 'Gói' },
      { to: '/teacher/settings', label: 'Cài đặt & Kết nối', short: 'Cài đặt' },
      { to: '/huong-dan-cai-dat', label: 'Cài đặt lên điện thoại', short: 'Cài ứng dụng' }
    ]
  }
  return [
    { to: '/student/dashboard', label: 'Tổng quan', short: 'Tổng quan' },
    { to: '/student/join-class', label: 'Vào lớp bằng mã', short: 'Vào lớp' },
    { to: '/student/assignments', label: 'Bài tập & Kết quả', short: 'Bài tập' },
    { to: '/student/account', label: 'Hồ sơ & Thành tích', short: 'Tài khoản' },
    { to: '/account/security', label: 'Bảo mật tài khoản', short: 'Bảo mật' }
  ]
})

const hasMoreNavigation = computed(() => navItems.value.length > 5)
const mobileBottomNav = computed(() => navItems.value.slice(0, hasMoreNavigation.value ? 4 : 5))

onMounted(async () => {
  if (!auth.loaded) {
    await auth.fetchSession()
  }
})

async function openNotifs() {
  notifOpen.value = !notifOpen.value
  if (notifOpen.value) {
    notifs.value = await apiRequest<NotificationItem[]>('/api/v1/notifications').catch(() => [])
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
  await auth.logout()
  await router.push('/login')
}
</script>

<template>
  <div class="min-h-screen bg-slate-50 text-slate-900 lg:flex">
    <a href="#ec-main" class="sr-only focus:not-sr-only focus:fixed focus:left-2 focus:top-2 focus:z-50 focus:rounded-lg focus:bg-white focus:p-3">Đến nội dung chính</a>
    <!-- Desktop Sidebar -->
    <aside
      class="hidden shrink-0 flex-col border-r border-slate-200 bg-white lg:flex"
      :class="collapsed && activeSection === 'teacher' ? 'w-[68px]' : activeSection === 'teacher' ? 'w-64' : 'w-60'"
    >
      <div class="flex h-16 items-center justify-between border-b border-slate-200 px-4">
        <router-link :to="activeSection === 'admin' ? '/admin/dashboard' : activeSection === 'teacher' ? '/teacher/dashboard' : '/student/dashboard'" class="flex items-center gap-2.5 overflow-hidden">
          <img src="/images/logo-ui.webp" alt="EasyConnect" class="h-8 w-auto shrink-0" />
          <span v-if="!(collapsed && activeSection === 'teacher')" class="truncate font-extrabold text-slate-900">EasyConnect</span>
        </router-link>
        <button
          v-if="activeSection === 'teacher'"
          type="button"
          class="rounded-lg p-1.5 text-xs font-semibold text-slate-500 hover:bg-slate-100"
          :title="collapsed ? 'Mở rộng' : 'Thu gọn'"
          @click="collapsed = !collapsed"
        >
          {{ collapsed ? '→' : '←' }}
        </button>
      </div>

      <nav class="flex-1 space-y-1 overflow-y-auto p-3">
        <router-link
          v-for="item in navItems"
          :key="item.to"
          :to="item.to"
          class="flex min-h-[42px] items-center gap-2 rounded-xl px-3 text-sm font-medium transition"
          :class="route.path === item.to || (item.to !== '/teacher/dashboard' && item.to !== '/student/dashboard' && item.to !== '/admin/dashboard' && route.path.startsWith(item.to))
            ? 'bg-blue-50 font-semibold text-blue-700'
            : 'text-slate-600 hover:bg-slate-100 hover:text-slate-900'"
        >
          <span class="h-2 w-2 shrink-0 rounded-full" :class="route.path.startsWith(item.to) ? 'bg-blue-600' : 'bg-slate-300'" />
          <span v-if="!(collapsed && activeSection === 'teacher')" class="truncate">{{ item.label }}</span>
        </router-link>
      </nav>

      <div class="border-t border-slate-200 p-3 text-xs text-slate-500">
        <router-link to="/account/security" class="block rounded-lg px-3 py-2 font-semibold text-slate-700 hover:bg-slate-100">
          {{ collapsed && activeSection === 'teacher' ? 'Bảo mật' : 'Bảo mật & Khôi phục' }}
        </router-link>
      </div>
    </aside>

    <!-- Main Content Column -->
    <div class="flex min-w-0 flex-1 flex-col pb-20 lg:pb-0">
      <header class="sticky top-0 z-30 border-b border-slate-200 bg-white/95 backdrop-blur">
        <div class="mx-auto flex h-14 max-w-7xl items-center justify-between gap-2 px-4 sm:h-16">
          <div class="flex min-w-0 items-center gap-2 lg:hidden">
            <img src="/images/logo-ui.webp" alt="EasyConnect" class="h-8 w-auto shrink-0" />
            <span class="truncate font-bold text-slate-900">EasyConnect</span>
          </div>

          <div class="hidden min-w-0 items-center gap-2 lg:flex">
            <label v-if="auth.workspaces.length > 0 && activeSection !== 'admin'" class="flex items-center gap-2 text-xs text-slate-500">
              <span>Không gian:</span>
              <select
                :value="auth.user?.active_workspace_public_id || ''"
                class="min-h-[36px] rounded-lg border border-slate-200 bg-slate-50 px-2.5 text-xs font-semibold text-slate-800"
                @change="onWorkspaceChange"
              >
                <option v-for="ws in auth.workspaces" :key="`${ws.public_id}-${ws.role}`" :value="ws.public_id">
                  {{ ws.name }} ({{ ws.role }})
                </option>
              </select>
            </label>
          </div>

          <div class="relative flex shrink-0 items-center gap-2">
            <button
              type="button"
              class="relative inline-flex min-h-[44px] items-center rounded-xl border border-slate-200 px-3 text-xs font-semibold text-slate-700 hover:bg-slate-50"
              @click="openNotifs"
            >
              Thông báo
              <span
                v-if="auth.unreadCount > 0"
                class="ml-1.5 inline-flex h-5 min-w-[20px] items-center justify-center rounded-full bg-blue-600 px-1.5 text-[11px] font-bold text-white"
              >
                {{ auth.unreadCount }}
              </span>
            </button>

            <div
              v-if="notifOpen"
              class="absolute right-0 top-14 z-50 w-80 max-w-[90vw] rounded-2xl border border-slate-200 bg-white p-4 shadow-xl"
            >
              <div class="mb-2 flex items-center justify-between">
                <span class="text-sm font-bold text-slate-900">Thông báo</span>
                <button type="button" class="text-xs font-semibold text-blue-600 hover:underline" @click="markAllRead">
                  Đọc tất cả
                </button>
              </div>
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
              class="min-h-[44px] whitespace-nowrap rounded-xl border border-slate-200 px-3 text-xs font-semibold text-slate-700 hover:bg-slate-100"
              @click="onLogout"
            >
              Đăng xuất
            </button>
          </div>
        </div>
      </header>

      <main id="ec-main" tabindex="-1" class="mx-auto w-full max-w-7xl flex-1 px-4 py-6">
        <slot />
      </main>
    </div>

    <nav v-show="mobileMenuOpen && hasMoreNavigation" id="workspace-mobile-menu" aria-label="Tất cả chức năng"
      class="fixed inset-x-0 bottom-[52px] z-40 max-h-[60dvh] overflow-y-auto rounded-t-2xl border bg-white p-3 shadow-xl lg:hidden"
      @keydown.esc="mobileMenuOpen = false">
      <router-link v-for="item in navItems" :key="item.to" :to="item.to"
        class="flex min-h-[44px] items-center rounded-lg px-3 text-sm font-medium hover:bg-blue-50"
        @click="mobileMenuOpen = false">{{ item.label }}</router-link>
    </nav>
    <nav aria-label="Điều hướng nhanh" class="fixed inset-x-0 bottom-0 z-40 grid grid-cols-5 border-t border-slate-200 bg-white lg:hidden">
      <router-link
        v-for="item in mobileBottomNav"
        :key="item.to"
        :to="item.to"
        class="flex min-h-[52px] flex-col items-center justify-center px-1 text-[11px] font-semibold"
        :class="route.path.startsWith(item.to) ? 'text-blue-600' : 'text-slate-500'"
        @click="mobileMenuOpen = false"
      >
        <span class="truncate">{{ item.short }}</span>
      </router-link>
      <button v-if="hasMoreNavigation" type="button" aria-controls="workspace-mobile-menu"
        :aria-expanded="mobileMenuOpen" class="min-h-[52px] px-1 text-[11px] font-semibold text-slate-700"
        @click="mobileMenuOpen = !mobileMenuOpen" @keydown.esc="mobileMenuOpen = false">{{ mobileMenuOpen ? 'Đóng' : 'Thêm' }}</button>
    </nav>
  </div>
</template>

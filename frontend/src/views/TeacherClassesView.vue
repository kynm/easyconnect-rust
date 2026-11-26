<script setup lang="ts">
import { computed, onMounted, ref } from 'vue'
import AppShell from '../components/AppShell.vue'
import { apiRequest, type ClassItem } from '../services/api'
import { useAuthStore } from '../stores/auth'
import { WORKSPACE_ICONS } from '../data/workspaceIcons'

const auth = useAuthStore()
const classes = ref<ClassItem[]>([])
const quota = ref<{ active_classes_count: number; max_active_classes: number | null }>()
const loadError = ref(false)
const formError = ref<string | null>(null)
const updatingClass = ref<string | null>(null)
const createDialog = ref<HTMLDialogElement>()
const createName = ref<HTMLInputElement>()
const loading = ref(true)
const search = ref('')
const statusFilter = ref<'ALL' | 'ACTIVE' | 'ARCHIVED'>('ACTIVE')
const groupFilter = ref<'all' | 'owned' | 'teaching'>('all')
const statuses = [{ value: 'ACTIVE', title: 'Đang hoạt động' }, { value: 'ARCHIVED', title: 'Lưu trữ' }, { value: 'ALL', title: 'Tất cả' }] as const
const groups = [{ value: 'all', title: 'Tất cả lớp' }, { value: 'owned', title: 'Lớp quản lý' }, { value: 'teaching', title: 'Lớp tham gia dạy' }] as const
const quotaReached = computed(() => quota.value?.max_active_classes != null && quota.value.active_classes_count >= quota.value.max_active_classes)
const initialClass = () => ({ name: '', subject: '', grade: '', school_year: '', description: '', join_policy: 'REQUIRE_APPROVAL' })
const form = ref(initialClass())
const error = ref<string | null>(null)
const saving = ref(false)

async function loadClasses() {
  loading.value = true
  loadError.value = false
  const [classList, subscription] = await Promise.allSettled([
    apiRequest<ClassItem[]>('/api/v1/classes'),
    apiRequest<{ active_classes_count: number; max_active_classes: number | null }>('/api/v1/subscription')
  ])
  if (classList.status === 'fulfilled') {
    classes.value = classList.value
  } else {
    loadError.value = true
  }
  quota.value = subscription.status === 'fulfilled' ? subscription.value : undefined
  loading.value = false
}

function openCreate() {
  formError.value = null
  createDialog.value?.showModal()
  createName.value?.focus()
}

function closeCreate() {
  if (!saving.value) createDialog.value?.close()
}

function cancelCreate(event: Event) {
  if (saving.value) event.preventDefault()
}
onMounted(loadClasses)

const filtered = computed(() =>
  classes.value.filter((c) => {
    const matchStatus = statusFilter.value === 'ALL' || c.status === statusFilter.value
    const q = search.value.trim().toLowerCase()
    const matchText =
      !q ||
      c.name.toLowerCase().includes(q) ||
      c.class_code.toLowerCase().includes(q) ||
      (c.subject || '').toLowerCase().includes(q)
    const ownClass = c.member_role === 'OWNER'
    const matchGroup = groupFilter.value === 'all' || (groupFilter.value === 'owned' ? ownClass : !ownClass)
    return matchStatus && matchText && matchGroup
  })
)

async function createClass() {
  saving.value = true
  formError.value = null
  try {
    await apiRequest('/api/v1/classes', {
      method: 'POST',
      body: JSON.stringify(form.value)
    })
    form.value = initialClass()
    statusFilter.value = 'ACTIVE'
    groupFilter.value = 'all'
    search.value = ''
    createDialog.value?.close()
    await loadClasses()
  } catch (e: unknown) {
    formError.value = e instanceof Error ? e.message : 'Không thể tạo lớp.'
  } finally {
    saving.value = false
  }
}

async function toggleArchive(cls: ClassItem) {
  if (cls.status === 'ACTIVE' && !window.confirm('Bạn có chắc chắn muốn lưu trữ lớp này? Lớp lưu trữ sẽ không tính vào hạn mức.')) return
  error.value = null
  updatingClass.value = cls.public_id
  try {
    const action = cls.status === 'ACTIVE' ? 'archive' : 'unarchive'
    await apiRequest(`/api/v1/classes/${encodeURIComponent(cls.public_id)}/${action}`, {
      method: 'POST',
      body: '{}'
    })
    await loadClasses()
  } catch (e: unknown) {
    error.value = e instanceof Error ? e.message : 'Không thể đổi trạng thái lớp.'
  } finally {
    updatingClass.value = null
  }
}
</script>

<template>
  <AppShell section="teacher">
    <div class="space-y-4 sm:space-y-6">
      <div class="relative overflow-hidden rounded-2xl border border-sky-200/70 bg-gradient-to-r from-sky-100 via-blue-50 to-indigo-100/70 p-4 sm:p-5">
        <div class="relative z-10 max-w-md pr-20 sm:pr-0">
          <p class="text-xs font-medium text-slate-600 sm:text-sm">Xin chào,</p>
          <p class="mt-0.5 break-words text-lg font-bold tracking-tight text-slate-900 sm:text-xl">{{ auth.user?.name }}</p>
          <p class="mt-1 text-xs text-slate-600 sm:text-sm">Chúc bạn một ngày dạy học hiệu quả!</p>
        </div>
        <img src="/images/teacher-dashboard-illustration.svg" alt="" class="pointer-events-none absolute -bottom-2 right-2 h-24 w-24 object-contain sm:right-6 sm:h-32 sm:w-48" />
      </div>

      <section class="space-y-3.5 rounded-2xl border border-slate-200/90 bg-white p-4 shadow-sm sm:p-5" aria-labelledby="teacher-class-list">
        <h1 id="teacher-class-list" class="text-base font-bold tracking-tight text-slate-900 sm:text-lg">Lớp học của tôi</h1>
        <p class="text-xs text-slate-600 sm:text-sm">Quản lý các lớp bạn phụ trách và được phân quyền tham gia.</p>
        <div class="grid grid-cols-2 gap-2.5 sm:gap-4">
          <div class="flex min-w-0 items-center gap-2 rounded-xl border border-blue-100 bg-blue-50/60 p-3">
            <svg aria-hidden="true" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" class="h-8 w-8 shrink-0 rounded-lg bg-blue-600 p-1.5 text-white"><path :d="WORKSPACE_ICONS.classes" /></svg>
            <p class="min-w-0 text-xs font-bold text-blue-700 sm:text-sm">{{ loading || loadError ? 'Lớp học' : `${classes.length} lớp truy cập` }}</p>
          </div>
          <div v-if="quota" class="rounded-xl border border-emerald-100 bg-emerald-50/60 p-3">
            <p class="text-sm font-extrabold text-slate-900">{{ quota.active_classes_count }} / {{ quota.max_active_classes ?? '∞' }}</p>
            <p class="text-xs text-slate-600">Hạn mức tạo lớp</p>
          </div>
        </div>
        <button type="button" aria-haspopup="dialog" class="min-h-[44px] w-full rounded-xl bg-blue-600 px-4 py-2 text-sm font-bold text-white shadow-sm hover:bg-blue-700" @click="openCreate">
          + Tạo lớp học mới
        </button>
      </section>

      <div v-if="quotaReached && statusFilter === 'ACTIVE'" class="space-y-2 rounded-2xl border border-amber-200 bg-amber-50 p-4 text-sm text-amber-900">
        <p class="font-bold">Đã dùng hết hạn mức lớp của gói dịch vụ.</p>
        <RouterLink to="/teacher/subscription" class="font-semibold text-blue-700 hover:underline">Xem gói dịch vụ →</RouterLink>
      </div>
      <p v-if="error" role="alert" class="rounded-xl border border-red-200 bg-red-50 p-3 text-sm text-red-700">{{ error }}</p>

      <dialog ref="createDialog" aria-labelledby="create-class-title" class="class-dialog w-[calc(100%_-_1.5rem)] max-w-xl overflow-y-auto rounded-2xl bg-white shadow-xl" @cancel="cancelCreate">
        <header class="flex items-center justify-between gap-2 bg-blue-600 px-4 py-3 text-white sm:px-5">
          <h2 id="create-class-title" class="text-base font-bold sm:text-lg">Tạo lớp học mới</h2>
          <button type="button" aria-label="Đóng cửa sổ tạo lớp" class="min-h-[44px] min-w-[44px] rounded-lg hover:bg-blue-700" :disabled="saving" @click="closeCreate">✕</button>
        </header>
        <form class="grid grid-cols-1 gap-4 p-4 sm:grid-cols-2 sm:p-5" @submit.prevent="createClass">
          <p v-if="formError" role="alert" class="rounded-xl bg-red-50 p-3 text-sm text-red-700 sm:col-span-2">{{ formError }}</p>
        <div>
          <label for="teacher-class-name" class="mb-1 block text-xs font-semibold text-slate-600">Tên lớp học *</label>
          <input id="teacher-class-name" ref="createName" v-model="form.name" type="text" required placeholder="VD: Toán 12A1" class="min-h-[44px] w-full rounded-xl border border-slate-300 px-3 text-sm" />
        </div>
        <div>
          <label for="teacher-class-subject" class="mb-1 block text-xs font-semibold text-slate-600">Môn học</label>
          <input id="teacher-class-subject" v-model="form.subject" type="text" placeholder="Toán học" class="min-h-[44px] w-full rounded-xl border border-slate-300 px-3 text-sm" />
        </div>
        <div>
          <label for="teacher-class-grade" class="mb-1 block text-xs font-semibold text-slate-600">Khối / Cấp</label>
          <input id="teacher-class-grade" v-model="form.grade" type="text" placeholder="12" class="min-h-[44px] w-full rounded-xl border border-slate-300 px-3 text-sm" />
        </div>
        <div>
          <label for="teacher-class-join-policy" class="mb-1 block text-xs font-semibold text-slate-600">Chính sách tham gia</label>
          <select id="teacher-class-join-policy" v-model="form.join_policy" class="min-h-[44px] w-full rounded-xl border border-slate-300 px-3 text-sm">
            <option value="AUTO_APPROVE">Tự động duyệt</option>
            <option value="REQUIRE_APPROVAL">Cần giáo viên duyệt</option>
            <option value="CLOSED">Đóng ghi danh</option>
          </select>
        </div>
        <label class="sm:col-span-2 block text-xs font-semibold text-slate-600">
          Mô tả / Thông báo giới thiệu
          <textarea v-model="form.description" rows="3" class="mt-1 block w-full rounded-xl border border-slate-300 px-3 py-2 text-sm" />
        </label>
        <div class="flex flex-wrap justify-end gap-2 sm:col-span-2">
          <button type="button" class="min-h-[44px] rounded-xl border border-slate-200 px-4 text-sm font-semibold text-slate-700 hover:bg-slate-50" :disabled="saving" @click="closeCreate">Hủy</button>
          <button type="submit" :disabled="saving" class="min-h-[44px] rounded-xl bg-blue-600 px-5 text-sm font-semibold text-white hover:bg-blue-700">
            {{ saving ? 'Đang tạo…' : 'Tạo lớp học' }}
          </button>
        </div>
        </form>
      </dialog>

      <div class="space-y-3 rounded-2xl border border-slate-200 bg-white p-4 shadow-sm">
        <label for="class-search" class="sr-only">Tìm theo tên lớp, môn học hoặc mã lớp</label>
        <input id="class-search" v-model="search" type="search" placeholder="Tìm theo tên lớp, môn học, mã lớp…" class="min-h-[44px] w-full rounded-xl border border-slate-300 bg-white px-3 text-sm" />
        <div class="flex flex-wrap gap-2" role="group" aria-label="Trạng thái lớp">
          <button v-for="status in statuses" :key="status.value" type="button" :aria-pressed="statusFilter === status.value"
            class="min-h-[44px] rounded-xl px-3 text-xs font-bold" :class="statusFilter === status.value ? 'bg-blue-600 text-white' : 'bg-slate-100 text-slate-700'"
            @click="statusFilter = status.value">{{ status.title }}</button>
        </div>
        <div class="flex flex-wrap gap-2" role="group" aria-label="Phạm vi lớp">
          <button v-for="group in groups" :key="group.value" type="button" :aria-pressed="groupFilter === group.value"
            class="min-h-[44px] rounded-xl px-3 text-xs font-bold" :class="groupFilter === group.value ? 'bg-slate-900 text-white' : 'bg-slate-100 text-slate-700'"
            @click="groupFilter = group.value">{{ group.title }}</button>
        </div>
      </div>

      <p v-if="loading" role="status" class="text-sm text-slate-600">Đang tải danh sách lớp…</p>
      <div v-else-if="loadError" class="space-y-2 rounded-2xl border border-slate-200 bg-white p-4">
        <p role="alert" class="text-sm text-red-700">Không thể tải danh sách lớp.</p>
        <button type="button" class="min-h-[44px] rounded-xl bg-blue-50 px-4 text-sm font-bold text-blue-700" @click="loadClasses">Thử lại</button>
      </div>
      <p v-else-if="!filtered.length" class="rounded-2xl border border-slate-200 bg-white p-6 text-center text-sm text-slate-600">Không tìm thấy lớp phù hợp.</p>
      <div v-else class="grid grid-cols-1 gap-4 sm:grid-cols-2 lg:grid-cols-3">
        <article v-for="cls in filtered" :key="cls.public_id" class="flex flex-col justify-between rounded-2xl border border-slate-200 bg-white p-5 shadow-sm">
          <div>
            <div class="flex items-start justify-between gap-2">
              <router-link :to="`/teacher/classes/${cls.public_id}`" class="min-w-0 break-words text-base font-bold text-slate-900 hover:text-blue-600">
                {{ cls.name }}
              </router-link>
              <span class="shrink-0 rounded-lg bg-blue-50 px-2 py-0.5 font-mono text-xs font-bold text-blue-700">{{ cls.class_code }}</span>
            </div>
            <p class="mt-2 text-xs text-slate-500">{{ cls.subject || 'Chưa gắn môn' }} · {{ cls.status }} · {{ cls.join_policy }}</p>
          </div>
          <div class="mt-4 flex flex-wrap items-center justify-between gap-2 border-t border-slate-100 pt-3">
            <router-link :to="`/teacher/classes/${cls.public_id}`" class="text-xs font-semibold text-blue-600 hover:underline">
              Mở lớp học →
            </router-link>
            <button v-if="cls.member_role === 'OWNER'" :disabled="updatingClass !== null" type="button" class="min-h-[44px] text-xs font-semibold text-slate-600 hover:text-slate-900 disabled:opacity-60" @click="toggleArchive(cls)">
              {{ cls.status === 'ACTIVE' ? 'Lưu trữ' : 'Khôi phục' }}
            </button>
          </div>
        </article>
      </div>
    </div>
  </AppShell>
</template>

<style scoped>
.class-dialog::backdrop { background: rgb(15 23 42 / 55%); }
</style>

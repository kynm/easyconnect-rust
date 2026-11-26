<script setup lang="ts">
import { computed, onMounted, ref } from 'vue'
import AppShell from '../components/AppShell.vue'
import { apiRequest, type ClassItem } from '../services/api'

const classes = ref<ClassItem[]>([])
const loading = ref(true)
const search = ref('')
const statusFilter = ref<'ALL' | 'ACTIVE' | 'ARCHIVED'>('ALL')
const showCreate = ref(false)
const initialClass = () => ({ name: '', subject: '', grade: '', school_year: '', description: '', join_policy: 'REQUIRE_APPROVAL' })
const form = ref(initialClass())
const error = ref<string | null>(null)
const saving = ref(false)

async function loadClasses() {
  loading.value = true
  try {
    classes.value = await apiRequest<ClassItem[]>('/api/v1/classes')
  } finally {
    loading.value = false
  }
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
    return matchStatus && matchText
  })
)

async function createClass() {
  saving.value = true
  error.value = null
  try {
    await apiRequest('/api/v1/classes', {
      method: 'POST',
      body: JSON.stringify(form.value)
    })
    form.value = initialClass()
    showCreate.value = false
    await loadClasses()
  } catch (e: unknown) {
    error.value = e instanceof Error ? e.message : 'Không thể tạo lớp.'
  } finally {
    saving.value = false
  }
}

async function toggleArchive(cls: ClassItem) {
  error.value = null
  try {
    const action = cls.status === 'ACTIVE' ? 'archive' : 'unarchive'
    await apiRequest(`/api/v1/classes/${encodeURIComponent(cls.public_id)}/${action}`, {
      method: 'POST',
      body: '{}'
    })
    await loadClasses()
  } catch (e: unknown) {
    error.value = e instanceof Error ? e.message : 'Không thể đổi trạng thái lớp.'
  }
}
</script>

<template>
  <AppShell section="teacher">
    <div class="space-y-6">
      <div class="flex flex-wrap items-center justify-between gap-3">
        <div>
          <h1 class="text-2xl font-extrabold text-slate-900">Quản lý lớp học</h1>
          <p class="text-sm text-slate-600">Tạo lớp mới, theo dõi mã tham gia và quản lý trạng thái hoạt động.</p>
        </div>
        <button
          type="button"
          class="min-h-[44px] rounded-xl bg-blue-600 px-4 text-sm font-semibold text-white hover:bg-blue-700"
          @click="showCreate = !showCreate"
        >
          {{ showCreate ? 'Đóng' : '+ Tạo lớp học mới' }}
        </button>
      </div>

      <div v-if="error" class="rounded-xl border border-red-200 bg-red-50 p-3 text-sm text-red-700">{{ error }}</div>

      <form v-if="showCreate" class="grid grid-cols-1 gap-4 rounded-2xl border border-blue-200 bg-white p-6 shadow-sm sm:grid-cols-2" @submit.prevent="createClass">
        <div>
          <label class="mb-1 block text-xs font-semibold text-slate-600">Tên lớp *</label>
          <input v-model="form.name" type="text" required placeholder="VD: Toán 12A1" class="min-h-[44px] w-full rounded-xl border border-slate-300 px-3 text-sm" />
        </div>
        <div>
          <label class="mb-1 block text-xs font-semibold text-slate-600">Môn học</label>
          <input v-model="form.subject" type="text" placeholder="Toán học" class="min-h-[44px] w-full rounded-xl border border-slate-300 px-3 text-sm" />
        </div>
        <div>
          <label class="mb-1 block text-xs font-semibold text-slate-600">Khối / Cấp</label>
          <input v-model="form.grade" type="text" placeholder="12" class="min-h-[44px] w-full rounded-xl border border-slate-300 px-3 text-sm" />
        </div>
        <div>
          <label class="mb-1 block text-xs font-semibold text-slate-600">Chính sách tham gia</label>
          <select v-model="form.join_policy" class="min-h-[44px] w-full rounded-xl border border-slate-300 px-3 text-sm">
            <option value="AUTO_APPROVE">Tự động duyệt</option>
            <option value="REQUIRE_APPROVAL">Cần giáo viên duyệt</option>
            <option value="CLOSED">Đóng ghi danh</option>
          </select>
        </div>
        <label class="sm:col-span-2 block text-xs font-semibold text-slate-600">
          Mô tả / Thông báo giới thiệu
          <textarea v-model="form.description" rows="3" class="mt-1 block w-full rounded-xl border border-slate-300 px-3 py-2 text-sm" />
        </label>
        <div class="sm:col-span-2 flex justify-end">
          <button type="submit" :disabled="saving" class="min-h-[44px] rounded-xl bg-blue-600 px-5 text-sm font-semibold text-white hover:bg-blue-700">
            {{ saving ? 'Đang tạo...' : 'Xác nhận tạo lớp' }}
          </button>
        </div>
      </form>

      <div class="flex flex-wrap gap-3">
        <input v-model="search" type="search" placeholder="Tìm theo tên lớp, môn học, mã lớp..." class="min-h-[44px] flex-1 rounded-xl border border-slate-300 bg-white px-3 text-sm" />
        <select v-model="statusFilter" class="min-h-[44px] rounded-xl border border-slate-300 bg-white px-3 text-sm">
          <option value="ALL">Tất cả trạng thái</option>
          <option value="ACTIVE">Đang hoạt động</option>
          <option value="ARCHIVED">Đã lưu trữ</option>
        </select>
      </div>

      <div v-if="loading" class="text-sm text-slate-500">Đang tải danh sách lớp...</div>
      <div v-else class="grid grid-cols-1 gap-4 sm:grid-cols-2 lg:grid-cols-3">
        <article v-for="cls in filtered" :key="cls.public_id" class="flex flex-col justify-between rounded-2xl border border-slate-200 bg-white p-5 shadow-sm">
          <div>
            <div class="flex items-start justify-between gap-2">
              <router-link :to="`/teacher/classes/${cls.public_id}`" class="text-base font-bold text-slate-900 hover:text-blue-600">
                {{ cls.name }}
              </router-link>
              <span class="rounded-lg bg-blue-50 px-2 py-0.5 font-mono text-xs font-bold text-blue-700">{{ cls.class_code }}</span>
            </div>
            <p class="mt-2 text-xs text-slate-500">{{ cls.subject || 'Chưa gắn môn' }} · {{ cls.status }} · {{ cls.join_policy }}</p>
          </div>
          <div class="mt-4 flex flex-wrap items-center justify-between gap-2 border-t border-slate-100 pt-3">
            <router-link :to="`/teacher/classes/${cls.public_id}`" class="text-xs font-semibold text-blue-600 hover:underline">
              Mở lớp học →
            </router-link>
            <button type="button" class="text-xs font-semibold text-slate-600 hover:text-slate-900" @click="toggleArchive(cls)">
              {{ cls.status === 'ACTIVE' ? 'Lưu trữ' : 'Khôi phục' }}
            </button>
          </div>
        </article>
      </div>
    </div>
  </AppShell>
</template>

<script setup lang="ts">
import { computed, ref, watch } from 'vue'
import { useRoute } from 'vue-router'
import AppShell from '../components/AppShell.vue'
import { apiRequest } from '../services/api'
import { useAuthStore } from '../stores/auth'

const route = useRoute()
const auth = useAuthStore()
const section = computed(() => route.path.replace(/^\/admin\//, ''))
const canManagePlans = computed(() => ['SUPER_ADMIN', 'ADMIN'].includes(auth.user?.default_role ?? ''))
const canManageOrders = computed(() => ['SUPER_ADMIN', 'ADMIN', 'FINANCE_ADMIN'].includes(auth.user?.default_role ?? ''))
const canBroadcast = computed(() => ['SUPER_ADMIN', 'ADMIN', 'SUPPORT_ADMIN'].includes(auth.user?.default_role ?? ''))
const canAssignAdministrators = computed(() => auth.user?.default_role === 'SUPER_ADMIN')
const administrator = ref({ publicId: '', role: '', saving: false })
const adminRoles = ['SUPER_ADMIN', 'ADMIN', 'FINANCE_ADMIN', 'SUPPORT_ADMIN', 'VIEWER', 'TEACHER']

const rows = ref<any[]>([])
const summary = ref<any | null>(null)
const loading = ref(false)
const msg = ref<string | null>(null)
const err = ref<string | null>(null)

const notifForm = ref({ title: '', body: '', target_role: 'ALL', priority: 'NORMAL' })
const planForm = ref({ code: '', name: '', price_year: '0.00', max_active_classes: 10 })

async function loadSection() {
  loading.value = true
  err.value = null
  msg.value = null
  rows.value = []
  summary.value = null
  try {
    switch (section.value) {
      case 'teachers':
        rows.value = await apiRequest('/api/v1/admin/teachers')
        break
      case 'tenants':
        rows.value = await apiRequest('/api/v1/admin/tenants')
        break
      case 'plans':
        rows.value = await apiRequest('/api/v1/admin/plans')
        break
      case 'subscriptions':
        rows.value = await apiRequest('/api/v1/admin/subscriptions')
        break
      case 'orders':
        rows.value = await apiRequest('/api/v1/admin/orders')
        break
      case 'payments':
        rows.value = await apiRequest('/api/v1/admin/payments')
        break
      case 'revenue':
        summary.value = await apiRequest('/api/v1/admin/revenue')
        rows.value = summary.value?.daily_metrics || []
        break
      case 'analytics':
        summary.value = await apiRequest('/api/v1/admin/analytics')
        break
      case 'audit-logs':
        rows.value = await apiRequest('/api/v1/admin/audit-logs')
        break
      case 'administrators':
        rows.value = await apiRequest('/api/v1/admin/administrators')
        break
      case 'system/deployment':
        rows.value = await apiRequest('/api/v1/admin/deployments')
        break
      default:
        break
    }
  } catch (e: unknown) {
    err.value = e instanceof Error ? e.message : 'Không thể tải dữ liệu quản trị.'
  } finally {
    loading.value = false
  }
}

watch(() => route.path, loadSection, { immediate: true })

async function approveOrder(pub: string) {
  await apiRequest(`/api/v1/admin/orders/${encodeURIComponent(pub)}/approve`, { method: 'POST', body: '{}' })
  msg.value = 'Đã duyệt đơn hàng và phát hành biên lai!'
  await loadSection()
}

async function rejectOrder(pub: string) {
  await apiRequest(`/api/v1/admin/orders/${encodeURIComponent(pub)}/reject`, {
    method: 'POST',
    body: JSON.stringify({ reason: 'Quản trị viên từ chối' })
  })
  msg.value = 'Đã từ chối đơn hàng.'
  await loadSection()
}

async function savePlan() {
  await apiRequest('/api/v1/admin/plans', { method: 'POST', body: JSON.stringify(planForm.value) })
  msg.value = 'Đã lưu gói dịch vụ.'
  await loadSection()
}

async function sendBroadcast() {
  if (!canBroadcast.value) return
  msg.value = null
  err.value = null
  try {
    const res = await apiRequest<{ recipients: number }>('/api/v1/admin/notifications', {
      method: 'POST',
      body: JSON.stringify(notifForm.value)
    })
    notifForm.value = { title: '', body: '', target_role: 'ALL', priority: 'NORMAL' }
    msg.value = `Đã tạo thông báo cho ${res.recipients} người dùng.`
  } catch (error) {
    err.value = error instanceof Error ? error.message : 'Không thể gửi thông báo.'
  }
}

async function saveAdministrator() {
  if (!canAssignAdministrators.value || administrator.value.saving) return
  administrator.value.saving = true
  err.value = null
  try {
    const target = administrator.value.publicId
    await apiRequest('/api/v1/admin/administrators', {
      method: 'POST',
      body: JSON.stringify({ user_public_id: target, role: administrator.value.role }),
    })
    administrator.value.publicId = ''
    if (auth.user?.public_id === target) await auth.fetchSession()
    await loadSection()
    msg.value = 'Đã lưu vai trò quản trị.'
  } catch (error) {
    err.value = error instanceof Error ? error.message : 'Không thể cập nhật vai trò.'
  } finally {
    administrator.value.saving = false
  }
}
</script>

<template>
  <AppShell section="admin">
    <div class="space-y-6">
      <div class="flex flex-wrap items-center justify-between gap-3">
        <h1 class="text-2xl font-extrabold uppercase text-slate-900">Quản trị: {{ section }}</h1>
        <div class="flex flex-wrap gap-2">
          <a href="/api/v1/admin/export/subscriptions" class="rounded-xl border border-slate-200 bg-white px-3 py-2 text-xs font-semibold text-slate-700">CSV Đăng ký</a>
          <a href="/api/v1/admin/export/payments" class="rounded-xl border border-slate-200 bg-white px-3 py-2 text-xs font-semibold text-slate-700">CSV Thanh toán</a>
          <a href="/api/v1/admin/export/revenue" class="rounded-xl border border-slate-200 bg-white px-3 py-2 text-xs font-semibold text-slate-700">CSV Doanh thu</a>
        </div>
      </div>

      <div v-if="msg" class="rounded-xl border border-emerald-200 bg-emerald-50 p-3 text-sm text-emerald-800">{{ msg }}</div>
      <div v-if="err" class="rounded-xl border border-red-200 bg-red-50 p-3 text-sm text-red-700">{{ err }}</div>

      <p v-if="section === 'notifications' && !canBroadcast" class="rounded-xl border bg-white p-4 text-sm">Vai trò hiện tại không được gửi thông báo.</p>
      <form v-if="section === 'notifications' && canBroadcast" class="space-y-3 rounded-2xl border border-slate-200 bg-white p-6" @submit.prevent="sendBroadcast">
        <h2 class="text-base font-bold text-slate-900">Phát thông báo toàn hệ thống</h2>
        <input v-model="notifForm.title" type="text" required placeholder="Tiêu đề thông báo" class="min-h-[44px] w-full rounded-xl border border-slate-300 px-3 text-sm" />
        <textarea v-model="notifForm.body" rows="3" required placeholder="Nội dung thông báo..." class="w-full rounded-xl border border-slate-300 p-3 text-sm" />
        <div class="flex flex-wrap items-center gap-3">
          <select v-model="notifForm.target_role" class="min-h-[44px] rounded-xl border border-slate-300 px-3 text-sm">
            <option value="ALL">Tất cả tài khoản</option>
            <option value="TEACHER">Chỉ Giáo viên</option>
            <option value="STUDENT">Chỉ Học sinh</option>
          </select>
          <button type="submit" class="min-h-[44px] rounded-xl bg-blue-600 px-5 text-sm font-semibold text-white">Gửi thông báo</button>
        </div>
      </form>

      <form v-if="section === 'plans' && canManagePlans" class="grid grid-cols-1 gap-3 rounded-2xl border border-slate-200 bg-white p-5 sm:grid-cols-4" @submit.prevent="savePlan">
        <input v-model="planForm.code" type="text" required placeholder="Mã gói (vd: pro)" class="min-h-[44px] rounded-xl border border-slate-300 px-3 text-sm" />
        <input v-model="planForm.name" type="text" required placeholder="Tên gói" class="min-h-[44px] rounded-xl border border-slate-300 px-3 text-sm" />
        <input v-model="planForm.price_year" type="text" required placeholder="Giá/năm" class="min-h-[44px] rounded-xl border border-slate-300 px-3 text-sm" />
        <button type="submit" class="min-h-[44px] rounded-xl bg-blue-600 px-4 text-sm font-semibold text-white">Lưu gói</button>
      </form>

      <div v-if="summary" class="grid grid-cols-2 gap-4 lg:grid-cols-4">
        <div v-for="(val, key) in summary" :key="key" class="rounded-2xl border border-slate-200 bg-white p-5">
          <template v-if="typeof val !== 'object'">
            <p class="text-xs font-semibold uppercase text-slate-500">{{ String(key).replaceAll('_', ' ') }}</p>
            <p class="mt-2 text-2xl font-extrabold text-blue-600">{{ val }}</p>
          </template>
        </div>
      </div>

      <div v-if="loading" class="text-sm text-slate-500">Đang tải dữ liệu...</div>
      <div v-else-if="rows.length > 0" class="overflow-x-auto rounded-2xl border border-slate-200 bg-white shadow-sm">
        <table class="min-w-full text-left text-xs">
          <thead class="border-b border-slate-200 bg-slate-50 uppercase text-slate-500">
            <tr>
              <th v-for="key in Object.keys(rows[0]).slice(0, 6)" :key="key" class="px-4 py-3">{{ key }}</th>
              <th v-if="section === 'orders'" class="px-4 py-3">Thao tác</th>
              <th v-if="section === 'administrators' && canAssignAdministrators" class="px-4 py-3">Vai trò</th>
            </tr>
          </thead>
          <tbody class="divide-y divide-slate-100">
            <tr v-for="(r, idx) in rows" :key="r.public_id || idx">
              <td v-for="key in Object.keys(rows[0]).slice(0, 6)" :key="key" class="max-w-[220px] truncate px-4 py-3 text-slate-700">
                {{ r[key] }}
              </td>
              <td v-if="section === 'orders'" class="px-4 py-3">
                <div v-if="canManageOrders && ['pending', 'pending_approval'].includes(String(r.order_status).toLowerCase())" class="flex gap-2">
                  <button type="button" class="rounded bg-emerald-600 px-2.5 py-1 font-semibold text-white" @click="approveOrder(r.public_id)">Duyệt</button>
                  <button type="button" class="rounded bg-red-600 px-2.5 py-1 font-semibold text-white" @click="rejectOrder(r.public_id)">Từ chối</button>
                </div>
                <span v-else class="text-slate-400">{{ r.order_status }}</span>
              </td>
              <td v-if="section === 'administrators' && canAssignAdministrators" class="px-4 py-3">
                <button v-if="administrator.publicId !== r.public_id" type="button" :disabled="administrator.saving"
                  class="min-h-[44px] whitespace-nowrap rounded-lg border px-3"
                  @click="administrator.publicId = r.public_id; administrator.role = r.default_role">Đổi vai trò</button>
                <form v-else class="flex items-center gap-2" @submit.prevent="saveAdministrator">
                  <select v-model="administrator.role" aria-label="Vai trò quản trị" class="min-h-[44px] rounded-lg border px-2">
                    <option v-for="role in adminRoles" :key="role" :value="role">{{ role }}</option>
                  </select>
                  <button :disabled="administrator.saving" class="min-h-[44px] rounded-lg bg-blue-700 px-3 text-white">Lưu</button>
                  <button type="button" :disabled="administrator.saving" class="min-h-[44px] rounded-lg border px-3" @click="administrator.publicId = ''">Hủy</button>
                </form>
              </td>
            </tr>
          </tbody>
        </table>
      </div>
    </div>
  </AppShell>
</template>

<script setup lang="ts">
import { onMounted, ref } from 'vue'
import AppShell from '../components/AppShell.vue'
import { apiRequest } from '../services/api'

interface AdminMetrics {
  total_users: number
  total_teachers: number
  total_students: number
  active_classes: number
  total_quizzes: number
  active_tenant_domains: number
}

const metrics = ref<AdminMetrics | null>(null)
const error = ref<string | null>(null)

onMounted(async () => {
  try {
    metrics.value = await apiRequest<AdminMetrics>('/api/v1/admin/dashboard')
  } catch (e: unknown) {
    error.value = e instanceof Error ? e.message : 'Không có quyền truy cập khu vực quản trị.'
  }
})
</script>

<template>
  <AppShell section="admin">
    <div class="space-y-6">
      <header class="flex flex-wrap items-center justify-between gap-3">
        <div>
          <h1 class="text-2xl font-extrabold text-slate-900">Quản trị hệ thống EasyConnect</h1>
          <p class="text-sm text-slate-500">Số liệu thực tế từ MySQL (zero dữ liệu mẫu)</p>
        </div>
        <a
          href="/api/v1/admin/export/teachers"
          class="inline-flex min-h-[44px] items-center rounded-xl bg-blue-600 px-4 text-sm font-semibold text-white hover:bg-blue-700"
        >
          Xuất CSV Giáo viên
        </a>
      </header>

      <div v-if="error" class="rounded-2xl border border-red-200 bg-red-50 p-5 text-sm text-red-700">
        {{ error }}
      </div>

      <div v-else-if="metrics" class="grid grid-cols-2 gap-4 lg:grid-cols-3">
        <div class="rounded-2xl border border-slate-200 bg-white p-5 shadow-sm">
          <p class="text-xs font-semibold uppercase text-slate-500">Tổng người dùng</p>
          <p class="mt-2 text-3xl font-extrabold text-slate-900">{{ metrics.total_users }}</p>
        </div>
        <div class="rounded-2xl border border-slate-200 bg-white p-5 shadow-sm">
          <p class="text-xs font-semibold uppercase text-slate-500">Giáo viên</p>
          <p class="mt-2 text-3xl font-extrabold text-blue-600">{{ metrics.total_teachers }}</p>
        </div>
        <div class="rounded-2xl border border-slate-200 bg-white p-5 shadow-sm">
          <p class="text-xs font-semibold uppercase text-slate-500">Học sinh</p>
          <p class="mt-2 text-3xl font-extrabold text-emerald-600">{{ metrics.total_students }}</p>
        </div>
        <div class="rounded-2xl border border-slate-200 bg-white p-5 shadow-sm">
          <p class="text-xs font-semibold uppercase text-slate-500">Lớp học đang hoạt động</p>
          <p class="mt-2 text-3xl font-extrabold text-slate-900">{{ metrics.active_classes }}</p>
        </div>
        <div class="rounded-2xl border border-slate-200 bg-white p-5 shadow-sm">
          <p class="text-xs font-semibold uppercase text-slate-500">Đề kiểm tra</p>
          <p class="mt-2 text-3xl font-extrabold text-slate-900">{{ metrics.total_quizzes }}</p>
        </div>
        <div class="rounded-2xl border border-slate-200 bg-white p-5 shadow-sm">
          <p class="text-xs font-semibold uppercase text-slate-500">Tên miền riêng hoạt động</p>
          <p class="mt-2 text-3xl font-extrabold text-indigo-600">{{ metrics.active_tenant_domains }}</p>
        </div>
      </div>
    </div>
  </AppShell>
</template>

<script setup lang="ts">
import { onMounted, ref } from 'vue'
import AppShell from '../components/AppShell.vue'
import { apiRequest } from '../services/api'

const sub = ref<any | null>(null)
const packages = ref<any[]>([])
const msg = ref<string | null>(null)

async function load() {
  const [s, p] = await Promise.all([
    apiRequest('/api/v1/subscription'),
    apiRequest<any[]>('/api/v1/packages')
  ])
  sub.value = s
  packages.value = p
}

onMounted(load)

async function orderPackage(code: string) {
  const res = await apiRequest<{ order_code: string; amount_due: string }>('/api/v1/orders', {
    method: 'POST',
    body: JSON.stringify({ package_code: code, payment_method: 'BANK_TRANSFER' })
  })
  msg.value = `Đã tạo đơn nâng cấp ${res.order_code} (${res.amount_due} VNĐ). Quản trị viên sẽ xác nhận và kích hoạt ngay.`
}
</script>

<template>
  <AppShell section="teacher">
    <div class="space-y-6">
      <h1 class="text-2xl font-extrabold text-slate-900">Gói dịch vụ &amp; Hạn mức lớp học</h1>
      <div v-if="msg" class="rounded-xl border border-emerald-200 bg-emerald-50 p-3 text-sm text-emerald-800">{{ msg }}</div>

      <div v-if="sub" class="ec-banner-gradient rounded-2xl p-6">
        <p class="text-xs font-semibold uppercase text-blue-700">Gói hiện tại</p>
        <h2 class="mt-1 text-2xl font-extrabold text-slate-900">{{ sub.package_name }} ({{ sub.status }})</h2>
        <p class="mt-2 text-sm text-slate-700">
          Lớp đang hoạt động: <strong>{{ sub.active_classes_count }} / {{ sub.max_active_classes ?? 'Không giới hạn' }}</strong> ·
          Dung lượng đã dùng: <strong>{{ Math.round(sub.storage_used_bytes / 1024) }} KB</strong>
        </p>
      </div>

      <div class="grid grid-cols-1 gap-5 md:grid-cols-3">
        <article v-for="pkg in packages" :key="pkg.code" class="flex flex-col justify-between rounded-2xl border border-slate-200 bg-white p-6 shadow-sm">
          <div>
            <h3 class="text-lg font-extrabold text-slate-900">{{ pkg.name }}</h3>
            <p class="mt-2 text-2xl font-extrabold text-blue-600">
              {{ Number(pkg.price_year) === 0 ? 'Miễn phí' : `${Number(pkg.price_year).toLocaleString('vi-VN')}₫/năm` }}
            </p>
            <p class="mt-2 text-xs text-slate-600">{{ pkg.description || `Tối đa ${pkg.max_active_classes ?? '∞'} lớp hoạt động` }}</p>
          </div>
          <button type="button" class="mt-5 min-h-[44px] w-full rounded-xl bg-blue-600 px-4 text-sm font-semibold text-white hover:bg-blue-700" @click="orderPackage(pkg.code)">
            Đăng ký / Gia hạn
          </button>
        </article>
      </div>
    </div>
  </AppShell>
</template>

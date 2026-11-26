<script setup lang="ts">
import { onMounted, ref } from 'vue'
import AppShell from '../components/AppShell.vue'
import { apiRequest } from '../services/api'

const domains = ref<any[]>([])
const tenant = ref<any | null>(null)
const hostname = ref('')
const msg = ref<string | null>(null)
const err = ref<string | null>(null)

async function load() {
  try {
    const res = await apiRequest<{ tenant: any; domains: any[] }>('/api/v1/domains')
    tenant.value = res.tenant
    domains.value = res.domains
  } catch {
    domains.value = []
  }
}

onMounted(load)

async function addDomain() {
  err.value = null
  msg.value = null
  try {
    await apiRequest('/api/v1/domains', {
      method: 'POST',
      body: JSON.stringify({ hostname: hostname.value })
    })
    hostname.value = ''
    msg.value = 'Đã thêm tên miền mới! Vui lòng trỏ CNAME và kiểm tra DNS.'
    await load()
  } catch (e: unknown) {
    err.value = e instanceof Error ? e.message : 'Không thể thêm tên miền.'
  }
}

async function verifyDomain(pub: string) {
  const res = await apiRequest<{ dns_resolved: boolean }>(`/api/v1/domains/${encodeURIComponent(pub)}/verify`, {
    method: 'POST',
    body: '{}'
  })
  msg.value = res.dns_resolved ? 'DNS đã phân giải thành công!' : 'DNS chưa trỏ về hệ thống.'
  await load()
}

async function deleteDomain(pub: string) {
  await apiRequest(`/api/v1/domains/${encodeURIComponent(pub)}`, { method: 'DELETE' })
  await load()
}
</script>

<template>
  <AppShell section="teacher">
    <div class="space-y-6">
      <h1 class="text-2xl font-extrabold text-slate-900">Cài đặt Trung tâm &amp; Tên miền riêng (Custom Domain)</h1>
      <div v-if="msg" class="rounded-xl border border-emerald-200 bg-emerald-50 p-3 text-sm text-emerald-800">{{ msg }}</div>
      <div v-if="err" class="rounded-xl border border-red-200 bg-red-50 p-3 text-sm text-red-700">{{ err }}</div>

      <form class="flex flex-wrap gap-3 rounded-2xl border border-slate-200 bg-white p-5" @submit.prevent="addDomain">
        <input v-model="hostname" type="text" required placeholder="VD: hoctap.trungtamabc.vn" class="min-h-[44px] flex-1 rounded-xl border border-slate-300 px-3 text-sm" />
        <button type="submit" class="min-h-[44px] rounded-xl bg-blue-600 px-5 text-sm font-semibold text-white">Thêm tên miền</button>
      </form>

      <div v-if="domains.length === 0" class="rounded-2xl border border-slate-200 bg-white p-6 text-sm text-slate-500">
        {{ tenant ? 'Chưa có tên miền nào.' : 'Tài khoản cá nhân chưa kích hoạt Tenant trung tâm.' }}
      </div>
      <div v-else class="space-y-3">
        <article v-for="d in domains" :key="d.public_id" class="rounded-2xl border border-slate-200 bg-white p-5 shadow-sm">
          <div class="flex flex-wrap items-center justify-between gap-3">
            <div>
              <h2 class="font-bold text-slate-900">{{ d.hostname }}</h2>
              <p class="mt-1 text-xs text-slate-500">Xác minh: {{ d.verification_status }} · Kết nối: {{ d.connection_status }} · CNAME → {{ d.cname_target }}</p>
            </div>
            <div class="flex gap-2">
              <button type="button" class="rounded-lg bg-blue-50 px-3 py-1.5 text-xs font-semibold text-blue-700" @click="verifyDomain(d.public_id)">Kiểm tra DNS</button>
              <button type="button" class="rounded-lg bg-red-50 px-3 py-1.5 text-xs font-semibold text-red-600" @click="deleteDomain(d.public_id)">Xóa</button>
            </div>
          </div>
        </article>
      </div>
    </div>
  </AppShell>
</template>

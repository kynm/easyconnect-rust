<script setup lang="ts">
import { onMounted, ref } from 'vue'
import AppShell from '../components/AppShell.vue'
import { apiRequest } from '../services/api'

const drive = ref<any | null>(null)
const err = ref<string | null>(null)

async function load() {
  drive.value = await apiRequest('/api/v1/google-drive/status')
}

onMounted(load)

async function connectDrive() {
  err.value = null
  try {
    const res = await apiRequest<{ authorization_url: string }>('/api/v1/google-drive/auth-url')
    window.location.href = res.authorization_url
  } catch (e: unknown) {
    err.value = e instanceof Error ? e.message : 'Google Drive OAuth chưa được cấu hình.'
  }
}

async function disconnectDrive() {
  await apiRequest('/api/v1/google-drive/disconnect', { method: 'POST', body: '{}' })
  await load()
}
</script>

<template>
  <AppShell section="teacher">
    <div class="space-y-6">
      <h1 class="text-2xl font-extrabold text-slate-900">Google Drive lưu trữ cá nhân (BYOD)</h1>
      <div v-if="err" class="rounded-xl border border-red-200 bg-red-50 p-3 text-sm text-red-700">{{ err }}</div>

      <div v-if="drive" class="rounded-2xl border border-slate-200 bg-white p-6 shadow-sm">
        <div class="flex flex-wrap items-center justify-between gap-4">
          <div>
            <p class="text-sm font-semibold text-slate-500">Trạng thái kết nối</p>
            <p class="mt-1 text-xl font-extrabold" :class="drive.connected ? 'text-emerald-600' : 'text-slate-900'">
              {{ drive.connected ? `Đã kết nối (${drive.email || 'Google Drive'})` : 'Chưa kết nối Drive (Đang dùng lưu trữ cục bộ)' }}
            </p>
            <p v-if="drive.root_folder_id" class="mt-1 font-mono text-xs text-slate-500">
              Thư mục gốc EasyConnect: {{ drive.root_folder_id }}
            </p>
          </div>
          <button v-if="!drive.connected" type="button" class="min-h-[44px] rounded-xl bg-blue-600 px-5 text-sm font-semibold text-white hover:bg-blue-700" @click="connectDrive">
            Kết nối Google Drive
          </button>
          <button v-else type="button" class="min-h-[44px] rounded-xl border border-red-300 px-5 text-sm font-semibold text-red-600 hover:bg-red-50" @click="disconnectDrive">
            Ngắt kết nối Drive
          </button>
        </div>
        <p class="mt-4 text-xs text-slate-600">
          Nguyên tắc EC-STORAGE-005: Khi ngắt kết nối Drive, hệ thống chỉ dừng tải mới lên Drive cá nhân mà không xóa tệp lịch sử của bạn.
        </p>
      </div>
    </div>
  </AppShell>
</template>

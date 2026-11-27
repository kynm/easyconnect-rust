<script setup lang="ts">
import { onMounted, ref } from 'vue'
import { useRoute, useRouter } from 'vue-router'
import AppShell from '../components/AppShell.vue'
import { apiRequest, type ClassItem } from '../services/api'

interface DriveStatus {
  connected: boolean
  required: boolean
  email: string | null
  last_synced_at: string | null
}
const route = useRoute()
const router = useRouter()
const drive = ref<DriveStatus | null>(null)
const err = ref<string | null>(null)
const msg = ref('')
const busy = ref(false)
const classes = ref<ClassItem[]>([])
const classId = ref('')
const folderUrl = ref('')

async function load() {
  drive.value = await apiRequest<DriveStatus>('/api/v1/google-drive/status')
  if (drive.value.connected) {
    classes.value = (await apiRequest<ClassItem[]>('/api/v1/classes')).filter(classroom => classroom.member_role === 'OWNER')
  }
}

onMounted(async () => {
  const outcome = route.query.drive
  if (outcome) {
    if (outcome === 'connected') msg.value = 'Đã kết nối Google Drive.'
    if (outcome === 'failed') err.value = 'Kết nối Drive chưa thành công. Hãy bắt đầu lại từ trang này.'
    if (outcome === 'declined') err.value = 'Bạn đã bỏ qua cấp quyền Google Drive.'
    await router.replace({ query: {} })
  }
  try {
    await load()
  } catch (error) {
    err.value = error instanceof Error ? error.message : 'Không thể tải trạng thái Drive.'
  }
})

async function connectDrive() {
  err.value = null
  busy.value = true
  try {
    const res = await apiRequest<{ authorization_url: string }>('/api/v1/google-drive/auth-url')
    window.location.href = res.authorization_url
  } catch (e: unknown) {
    err.value = e instanceof Error ? e.message : 'Google Drive OAuth chưa được cấu hình.'
    busy.value = false
  }
}

async function disconnectDrive() {
  busy.value = true
  err.value = null
  msg.value = ''
  try {
    const result = await apiRequest<{ remote_revoked: boolean }>('/api/v1/google-drive/disconnect', { method: 'POST' })
    await load()
    msg.value = result.remote_revoked
      ? 'Đã ngắt kết nối và thu hồi quyền Drive.'
      : 'Đã ngắt kết nối EasyConnect. Bạn có thể kiểm tra quyền của ứng dụng trong tài khoản Google.'
  } catch (error) {
    err.value = error instanceof Error ? error.message : 'Không thể ngắt kết nối Drive.'
  } finally {
    busy.value = false
  }
}

async function syncClass() {
  if (!classId.value || busy.value) return
  busy.value = true
  err.value = null
  msg.value = ''
  folderUrl.value = ''
  try {
    const result = await apiRequest<{ folder_url: string; synced_at: string }>(
      `/api/v1/google-drive/classes/${encodeURIComponent(classId.value)}/sync-metadata`,
      { method: 'POST' },
    )
    folderUrl.value = result.folder_url
    if (drive.value) drive.value.last_synced_at = result.synced_at
    msg.value = 'Đã cập nhật tệp class.json trên Google Drive.'
  } catch (error) {
    err.value = error instanceof Error ? error.message : 'Không thể đồng bộ thông tin lớp.'
  } finally {
    busy.value = false
  }
}
</script>

<template>
  <AppShell section="teacher">
    <div class="space-y-6">
      <h1 class="text-2xl font-extrabold text-slate-900">Google Drive lưu trữ cá nhân (BYOD)</h1>
      <p v-if="err" role="alert" class="rounded-xl border border-red-200 bg-red-50 p-3 text-sm text-red-700">{{ err }}</p>
      <p v-if="msg" role="status" class="rounded-xl bg-emerald-50 p-3 text-sm text-emerald-800">{{ msg }}</p>

      <div v-if="drive" class="rounded-2xl border border-slate-200 bg-white p-6 shadow-sm">
        <div class="flex flex-wrap items-center justify-between gap-4">
          <div>
            <p class="text-sm font-semibold text-slate-500">Trạng thái kết nối</p>
            <p class="mt-1 text-xl font-extrabold" :class="drive.connected ? 'text-emerald-600' : 'text-slate-900'">
              {{ drive.connected ? `Đã kết nối (${drive.email || 'Google Drive'})` : 'Chưa kết nối Drive' }}
            </p>
            <p v-if="drive.last_synced_at" class="mt-1 text-xs text-slate-500">Đồng bộ lần cuối · {{ new Date(drive.last_synced_at).toLocaleString('vi-VN') }}</p>
          </div>
          <button v-if="!drive.connected" type="button" :disabled="busy" class="min-h-[44px] rounded-xl bg-blue-600 px-5 text-sm font-semibold text-white disabled:opacity-50" @click="connectDrive">
            Kết nối Google Drive
          </button>
          <button v-else type="button" :disabled="busy" class="min-h-[44px] rounded-xl border border-red-300 px-5 text-sm font-semibold text-red-600 disabled:opacity-50" @click="disconnectDrive">
            Ngắt kết nối Drive
          </button>
        </div>
        <p v-if="drive.required && !drive.connected" class="mt-4 text-sm text-slate-600">Môi trường này yêu cầu kết nối Drive cá nhân.</p>
      </div>
      <form v-if="drive?.connected" class="space-y-3 rounded-2xl border bg-white p-4" @submit.prevent="syncClass">
        <h2 class="font-bold">Đồng bộ thông tin lớp</h2>
        <label class="block text-sm">Lớp do bạn sở hữu
          <select v-model="classId" required class="mt-1 block min-h-[44px] w-full rounded-lg border px-3">
            <option value="">Chọn lớp</option>
            <option v-for="classroom in classes" :key="classroom.public_id" :value="classroom.public_id">{{ classroom.name }}</option>
          </select>
        </label>
        <button :disabled="busy || !classId" class="min-h-[44px] rounded-lg bg-blue-700 px-4 text-sm font-semibold text-white disabled:opacity-50">Đồng bộ tệp class.json</button>
        <a v-if="folderUrl" :href="folderUrl" target="_blank" rel="noopener noreferrer" class="ml-3 text-sm font-semibold text-blue-700 underline">Mở thư mục</a>
      </form>
    </div>
  </AppShell>
</template>

<script setup lang="ts">
import { onMounted, ref } from 'vue'
import AppShell from '../components/AppShell.vue'
import { useAuthStore } from '../stores/auth'
import { apiRequest, apiUpload } from '../services/api'

interface SecurityInfo {
  has_password: boolean
  email: string | null
  has_recovery_code: boolean
  google_linked: boolean
}

const auth = useAuthStore()
const sec = ref<SecurityInfo | null>(null)
const displayName = ref('')
const currentPassword = ref('')
const newPassword = ref('')
const newRecoveryCode = ref<string | null>(null)
const message = ref<string | null>(null)
const error = ref<string | null>(null)

async function load() {
  if (!auth.loaded) await auth.fetchSession()
  displayName.value = auth.user?.name || ''
  sec.value = await apiRequest<SecurityInfo>('/api/v1/account/security')
}

onMounted(load)

async function saveName() {
  message.value = null
  error.value = null
  try {
    const res = await apiRequest<{ name: string }>('/api/v1/me/name', {
      method: 'PATCH',
      body: JSON.stringify({ name: displayName.value })
    })
    if (auth.user) auth.user.name = res.name
    message.value = 'Đã cập nhật họ tên thành công.'
  } catch (e: unknown) {
    error.value = e instanceof Error ? e.message : 'Lỗi cập nhật tên.'
  }
}

async function onAvatarUpload(e: Event) {
  const input = e.target as HTMLInputElement
  const file = input.files?.[0]
  if (!file) return
  message.value = null
  error.value = null
  try {
    const fd = new FormData()
    fd.append('avatar', file)
    await apiUpload('/api/v1/me/avatar', fd)
    message.value = 'Đã tải lên và chuẩn hóa ảnh đại diện.'
  } catch (err: unknown) {
    error.value = err instanceof Error ? err.message : 'Lỗi tải ảnh đại diện.'
  }
}

async function changePassword() {
  message.value = null
  error.value = null
  try {
    await apiRequest('/api/v1/account/security/password', {
      method: 'POST',
      body: JSON.stringify({
        current_password: currentPassword.value || null,
        new_password: newPassword.value
      })
    })
    currentPassword.value = ''
    newPassword.value = ''
    message.value = 'Đã cập nhật mật khẩu mới bằng Argon2id.'
  } catch (e: unknown) {
    error.value = e instanceof Error ? e.message : 'Không thể đổi mật khẩu.'
  }
}

async function regenRecoveryCode() {
  message.value = null
  error.value = null
  try {
    const res = await apiRequest<{ recovery_code: string }>(
      '/api/v1/account/security/recovery-code',
      { method: 'POST', body: '{}' }
    )
    newRecoveryCode.value = res.recovery_code
    message.value = 'Đã tạo mã khôi phục mới. Hãy lưu lại ngay ở nơi an toàn.'
  } catch (e: unknown) {
    error.value = e instanceof Error ? e.message : 'Không thể tạo mã khôi phục.'
  }
}
</script>

<template>
  <AppShell>
    <div class="space-y-6">
      <div>
        <h1 class="text-2xl font-extrabold text-slate-900">Hồ sơ &amp; Bảo mật tài khoản</h1>
        <p class="text-sm text-slate-600">Quản lý thông tin cá nhân, mật khẩu Argon2id và mã khôi phục ngoại tuyến.</p>
      </div>

      <div v-if="message" class="rounded-xl border border-emerald-200 bg-emerald-50 p-3 text-sm text-emerald-800">{{ message }}</div>
      <div v-if="error" class="rounded-xl border border-red-200 bg-red-50 p-3 text-sm text-red-700">{{ error }}</div>

      <div class="grid grid-cols-1 gap-6 lg:grid-cols-2">
        <section class="rounded-2xl border border-slate-200 bg-white p-6 shadow-sm">
          <h2 class="text-base font-bold text-slate-900">Thông tin hiển thị</h2>
          <form class="mt-4 space-y-4" @submit.prevent="saveName">
            <div>
              <label class="mb-1 block text-xs font-semibold text-slate-600" for="sec-name">Họ tên</label>
              <input id="sec-name" v-model="displayName" type="text" required class="min-h-[44px] w-full rounded-xl border border-slate-300 px-3 text-sm" />
            </div>
            <div>
              <label class="mb-1 block text-xs font-semibold text-slate-600" for="sec-avatar">Ảnh đại diện (PNG/JPG/WebP ≤ 5MB)</label>
              <input id="sec-avatar" type="file" accept="image/png,image/jpeg,image/webp" class="text-xs text-slate-600" @change="onAvatarUpload" />
            </div>
            <button type="submit" class="min-h-[44px] rounded-xl bg-blue-600 px-4 text-sm font-semibold text-white hover:bg-blue-700">
              Lưu thông tin
            </button>
          </form>
        </section>

        <section class="rounded-2xl border border-slate-200 bg-white p-6 shadow-sm">
          <h2 class="text-base font-bold text-slate-900">Đổi mật khẩu</h2>
          <form class="mt-4 space-y-4" @submit.prevent="changePassword">
            <div v-if="sec?.has_password">
              <label class="mb-1 block text-xs font-semibold text-slate-600" for="cur-pw">Mật khẩu hiện tại</label>
              <input id="cur-pw" v-model="currentPassword" type="password" class="min-h-[44px] w-full rounded-xl border border-slate-300 px-3 text-sm" />
            </div>
            <div>
              <label class="mb-1 block text-xs font-semibold text-slate-600" for="new-pw">Mật khẩu mới (≥ 8 ký tự)</label>
              <input id="new-pw" v-model="newPassword" type="password" required minlength="8" class="min-h-[44px] w-full rounded-xl border border-slate-300 px-3 text-sm" />
            </div>
            <button type="submit" class="min-h-[44px] rounded-xl bg-slate-900 px-4 text-sm font-semibold text-white hover:bg-slate-800">
              Cập nhật mật khẩu
            </button>
          </form>
        </section>
      </div>

      <section class="rounded-2xl border border-slate-200 bg-white p-6 shadow-sm">
        <div class="flex flex-wrap items-center justify-between gap-3">
          <div>
            <h2 class="text-base font-bold text-slate-900">Mã khôi phục ngoại tuyến 192-bit</h2>
            <p class="mt-1 text-xs text-slate-600">
              Trạng thái: <strong>{{ sec?.has_recovery_code ? 'Đã kích hoạt' : 'Chưa tạo' }}</strong> · Google OAuth: <strong>{{ sec?.google_linked ? 'Đã liên kết' : 'Chưa liên kết' }}</strong>
            </p>
          </div>
          <button type="button" class="min-h-[44px] rounded-xl border border-blue-600 px-4 text-sm font-semibold text-blue-600 hover:bg-blue-50" @click="regenRecoveryCode">
            Tạo lại mã khôi phục
          </button>
        </div>
        <div v-if="newRecoveryCode" class="mt-4 rounded-xl border border-amber-300 bg-amber-50 p-4">
          <p class="text-xs font-semibold text-amber-800">Mã khôi phục chỉ hiển thị một lần:</p>
          <p class="mt-1 select-all break-all font-mono text-sm font-bold text-slate-900">{{ newRecoveryCode }}</p>
        </div>
      </section>
    </div>
  </AppShell>
</template>

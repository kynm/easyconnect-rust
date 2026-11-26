<script setup lang="ts">
import { ref } from 'vue'
import { apiRequest } from '../services/api'

const identifier = ref('')
const recoveryCode = ref('')
const newPassword = ref('')
const confirmation = ref('')
const submitting = ref(false)
const email = ref('')
const message = ref<string | null>(null)
const nextRecoveryCode = ref<string | null>(null)
const error = ref<string | null>(null)

async function submitRecovery() {
  error.value = null
  message.value = null
  if (newPassword.value !== confirmation.value) {
    error.value = 'Mật khẩu xác nhận không khớp.'
    return
  }
  submitting.value = true
  try {
    const res = await apiRequest<{ recovered: boolean; new_recovery_code: string }>(
      '/api/v1/auth/recover-account',
      {
        method: 'POST',
        body: JSON.stringify({
          identifier: identifier.value,
          recovery_code: recoveryCode.value,
          new_password: newPassword.value
        })
      }
    )
    nextRecoveryCode.value = res.new_recovery_code
    recoveryCode.value = ''
    newPassword.value = ''
    confirmation.value = ''
    message.value = 'Khôi phục mật khẩu thành công! Vui lòng lưu mã khôi phục mới bên dưới.'
  } catch (e: unknown) {
    error.value = e instanceof Error ? e.message : 'Khôi phục thất bại.'
  } finally {
    submitting.value = false
  }
}

async function submitForgot() {
  error.value = null
  message.value = null
  submitting.value = true
  try {
    const res = await apiRequest<{ message: string }>('/api/v1/auth/forgot-password', {
      method: 'POST',
      body: JSON.stringify({ email: email.value })
    })
    message.value = res.message
  } catch (e: unknown) {
    error.value = e instanceof Error ? e.message : 'Không thể gửi yêu cầu.'
  } finally {
    submitting.value = false
  }
}
</script>

<template>
  <main class="mx-auto max-w-md space-y-6 px-4 py-8 text-slate-700">
    <h1 class="text-2xl font-bold">Khôi phục tài khoản</h1>

    <p v-if="error" role="alert" class="rounded-xl border border-red-200 bg-red-50 p-3 text-sm text-red-700">{{ error }}</p>
    <p v-if="message" role="status" class="rounded-xl border border-emerald-200 bg-emerald-50 p-3 text-sm text-emerald-800">{{ message }}</p>
    <div v-if="nextRecoveryCode" class="rounded-xl border border-amber-300 bg-amber-50 p-3">
      <p class="text-xs font-semibold text-amber-800">Mã khôi phục mới</p>
      <p class="mt-1 select-all break-all font-mono text-xs font-bold text-slate-900">{{ nextRecoveryCode }}</p>
    </div>

    <section class="rounded-2xl border border-slate-200 p-4">
      <h2 class="font-semibold">Bằng email đã xác minh</h2>
      <form @submit.prevent="submitForgot">
        <label for="fg-email">Email</label>
        <input id="fg-email" v-model="email" type="email" autocomplete="email" required class="recovery-input" />
        <button :disabled="submitting" type="submit" class="recovery-button">Gửi liên kết khôi phục</button>
      </form>
    </section>

    <section class="rounded-2xl border border-slate-200 p-4">
      <h2 class="font-semibold">Bằng mã khôi phục đã lưu</h2>
      <form @submit.prevent="submitRecovery">
        <label for="rec-id">Tên đăng nhập hoặc email</label>
        <input id="rec-id" v-model="identifier" autocomplete="username" required class="recovery-input" />
        <label for="rec-code">Mã khôi phục</label>
        <input id="rec-code" v-model="recoveryCode" autocomplete="off" required class="recovery-input" />
        <label for="rec-pw">Mật khẩu mới</label>
        <input id="rec-pw" v-model="newPassword" type="password" autocomplete="new-password" minlength="8" required class="recovery-input" />
        <label for="rec-confirmation">Xác nhận mật khẩu</label>
        <input id="rec-confirmation" v-model="confirmation" type="password" autocomplete="new-password" minlength="8" required class="recovery-input" />
        <button :disabled="submitting" type="submit" class="recovery-button">Đặt lại mật khẩu</button>
      </form>
    </section>
    <RouterLink to="/login" class="text-blue-600 hover:underline">Quay lại đăng nhập</RouterLink>
  </main>
</template>

<style scoped>
main {
  font-family: 'Plus Jakarta Sans', system-ui, sans-serif;
}
.recovery-input {
  @apply mt-1 block min-h-[44px] w-full rounded-xl border border-slate-300 px-3 py-2;
}
.recovery-button {
  @apply mt-3 min-h-[44px] rounded-xl bg-blue-600 px-4 py-2 text-white hover:bg-blue-700 disabled:opacity-60;
}
</style>

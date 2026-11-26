<script setup lang="ts">
import { ref } from 'vue'
import { apiRequest } from '../services/api'

const mode = ref<'recovery' | 'forgot'>('recovery')
const identifier = ref('')
const recoveryCode = ref('')
const newPassword = ref('')
const email = ref('')
const message = ref<string | null>(null)
const nextRecoveryCode = ref<string | null>(null)
const error = ref<string | null>(null)

async function submitRecovery() {
  error.value = null
  message.value = null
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
    message.value = 'Khôi phục mật khẩu thành công! Vui lòng lưu mã khôi phục mới bên dưới.'
  } catch (e: unknown) {
    error.value = e instanceof Error ? e.message : 'Khôi phục thất bại.'
  }
}

async function submitForgot() {
  error.value = null
  message.value = null
  try {
    const res = await apiRequest<{ message: string }>('/api/v1/auth/forgot-password', {
      method: 'POST',
      body: JSON.stringify({ email: email.value })
    })
    message.value = res.message
  } catch (e: unknown) {
    error.value = e instanceof Error ? e.message : 'Không thể gửi yêu cầu.'
  }
}
</script>

<template>
  <div class="flex min-h-screen items-center justify-center bg-slate-50 px-4 py-10">
    <div class="w-full max-w-md rounded-2xl border border-slate-200 bg-white p-6 shadow-sm sm:p-8">
      <div class="mb-5 text-center">
        <img src="/images/logo-ui.webp" alt="EasyConnect" class="mx-auto h-10 w-auto" />
        <h1 class="mt-3 text-xl font-extrabold text-slate-900">Khôi phục tài khoản</h1>
      </div>

      <div class="mb-5 grid grid-cols-2 gap-2 rounded-xl bg-slate-100 p-1">
        <button type="button" class="min-h-[40px] rounded-lg text-xs font-semibold" :class="mode === 'recovery' ? 'bg-white text-blue-600 shadow-sm' : 'text-slate-600'" @click="mode = 'recovery'">
          Mã khôi phục
        </button>
        <button type="button" class="min-h-[40px] rounded-lg text-xs font-semibold" :class="mode === 'forgot' ? 'bg-white text-blue-600 shadow-sm' : 'text-slate-600'" @click="mode = 'forgot'">
          Quên mật khẩu Email
        </button>
      </div>

      <div v-if="error" class="mb-4 rounded-xl border border-red-200 bg-red-50 p-3 text-sm text-red-700">{{ error }}</div>
      <div v-if="message" class="mb-4 rounded-xl border border-emerald-200 bg-emerald-50 p-3 text-sm text-emerald-800">{{ message }}</div>
      <div v-if="nextRecoveryCode" class="mb-4 rounded-xl border border-amber-300 bg-amber-50 p-3">
        <p class="text-xs font-semibold text-amber-800">Mã khôi phục mới:</p>
        <p class="mt-1 select-all break-all font-mono text-xs font-bold text-slate-900">{{ nextRecoveryCode }}</p>
      </div>

      <form v-if="mode === 'recovery'" class="space-y-4" @submit.prevent="submitRecovery">
        <div>
          <label class="mb-1 block text-xs font-semibold text-slate-600" for="rec-id">Tên đăng nhập hoặc Email</label>
          <input id="rec-id" v-model="identifier" type="text" required class="min-h-[44px] w-full rounded-xl border border-slate-300 px-3 text-sm" />
        </div>
        <div>
          <label class="mb-1 block text-xs font-semibold text-slate-600" for="rec-code">Mã khôi phục 192-bit</label>
          <input id="rec-code" v-model="recoveryCode" type="text" required class="min-h-[44px] w-full rounded-xl border border-slate-300 px-3 font-mono text-xs" />
        </div>
        <div>
          <label class="mb-1 block text-xs font-semibold text-slate-600" for="rec-pw">Mật khẩu mới (≥ 8 ký tự)</label>
          <input id="rec-pw" v-model="newPassword" type="password" required minlength="8" class="min-h-[44px] w-full rounded-xl border border-slate-300 px-3 text-sm" />
        </div>
        <button type="submit" class="min-h-[44px] w-full rounded-xl bg-blue-600 px-4 text-sm font-semibold text-white hover:bg-blue-700">
          Đặt lại mật khẩu ngay
        </button>
      </form>

      <form v-else class="space-y-4" @submit.prevent="submitForgot">
        <div>
          <label class="mb-1 block text-xs font-semibold text-slate-600" for="fg-email">Email đã đăng ký</label>
          <input id="fg-email" v-model="email" type="email" required class="min-h-[44px] w-full rounded-xl border border-slate-300 px-3 text-sm" />
        </div>
        <button type="submit" class="min-h-[44px] w-full rounded-xl bg-blue-600 px-4 text-sm font-semibold text-white hover:bg-blue-700">
          Gửi yêu cầu đặt lại mật khẩu
        </button>
      </form>

      <p class="mt-5 text-center text-sm text-slate-600">
        <router-link to="/login" class="font-semibold text-blue-600 hover:underline">← Quay lại đăng nhập</router-link>
      </p>
    </div>
  </div>
</template>

<script setup lang="ts">
import { ref } from 'vue'
import { useRouter } from 'vue-router'
import { useAuthStore } from '../stores/auth'

const auth = useAuthStore()
const router = useRouter()

const name = ref('')
const username = ref('')
const email = ref('')
const password = ref('')
const role = ref<'TEACHER' | 'STUDENT'>('STUDENT')
const error = ref<string | null>(null)
const submitting = ref(false)
const recoveryCode = ref<string | null>(null)

async function onSubmit() {
  error.value = null
  submitting.value = true
  try {
    const res = await auth.register({
      name: name.value,
      username: username.value,
      email: email.value || undefined,
      password: password.value,
      role: role.value
    })
    recoveryCode.value = res.recovery_code
  } catch (e: unknown) {
    error.value = e instanceof Error ? e.message : 'Đăng ký thất bại.'
  } finally {
    submitting.value = false
  }
}

async function continueAfterRecovery() {
  const target = role.value === 'TEACHER' ? '/teacher/dashboard' : '/student/dashboard'
  await router.push(target)
}
</script>

<template>
  <div class="flex min-h-screen items-center justify-center bg-slate-50 px-4 py-10">
    <div class="w-full max-w-md rounded-2xl border border-slate-200 bg-white p-6 shadow-sm sm:p-8">
      <div class="mb-6 flex flex-col items-center text-center">
        <img src="/images/logo-ui.webp" alt="EasyConnect" class="h-12 w-auto" />
        <h1 class="mt-3 text-xl font-bold text-slate-900">Tạo tài khoản EasyConnect</h1>
      </div>

      <div v-if="recoveryCode" class="space-y-4">
        <div class="rounded-xl border border-amber-200 bg-amber-50 p-4 text-sm text-amber-900">
          <p class="font-bold">Lưu lại mã khôi phục tài khoản (chỉ hiển thị 1 lần):</p>
          <p class="mt-2 break-all rounded-lg bg-white p-2.5 font-mono text-xs font-bold tracking-wider">
            {{ recoveryCode }}
          </p>
        </div>
        <button
          type="button"
          class="min-h-[44px] w-full rounded-xl bg-blue-600 px-4 text-sm font-semibold text-white hover:bg-blue-700"
          @click="continueAfterRecovery"
        >
          Tôi đã lưu mã, vào trang chính
        </button>
      </div>

      <form v-else class="space-y-4" @submit.prevent="onSubmit">
        <div
          v-if="error"
          class="rounded-xl border border-red-200 bg-red-50 px-4 py-3 text-sm text-red-700"
        >
          {{ error }}
        </div>

        <div class="grid grid-cols-2 gap-2">
          <button
            type="button"
            class="min-h-[44px] rounded-xl border text-sm font-semibold"
            :class="role === 'STUDENT' ? 'border-blue-600 bg-blue-50 text-blue-700' : 'border-slate-200 text-slate-600'"
            @click="role = 'STUDENT'"
          >
            Học sinh
          </button>
          <button
            type="button"
            class="min-h-[44px] rounded-xl border text-sm font-semibold"
            :class="role === 'TEACHER' ? 'border-blue-600 bg-blue-50 text-blue-700' : 'border-slate-200 text-slate-600'"
            @click="role = 'TEACHER'"
          >
            Giáo viên
          </button>
        </div>

        <div>
          <label class="mb-1 block text-sm font-medium text-slate-700" for="name">Họ và tên</label>
          <input
            id="name"
            v-model="name"
            type="text"
            required
            class="min-h-[44px] w-full rounded-xl border border-slate-300 px-3.5 text-sm"
          />
        </div>

        <div>
          <label class="mb-1 block text-sm font-medium text-slate-700" for="username">Tên đăng nhập (4–30 ký tự)</label>
          <input
            id="username"
            v-model="username"
            type="text"
            required
            class="min-h-[44px] w-full rounded-xl border border-slate-300 px-3.5 text-sm"
          />
        </div>

        <div>
          <label class="mb-1 block text-sm font-medium text-slate-700" for="email">Email (không bắt buộc)</label>
          <input
            id="email"
            v-model="email"
            type="email"
            class="min-h-[44px] w-full rounded-xl border border-slate-300 px-3.5 text-sm"
          />
        </div>

        <div>
          <label class="mb-1 block text-sm font-medium text-slate-700" for="password">Mật khẩu (tối thiểu 8 ký tự)</label>
          <input
            id="password"
            v-model="password"
            type="password"
            required
            minlength="8"
            class="min-h-[44px] w-full rounded-xl border border-slate-300 px-3.5 text-sm"
          />
        </div>

        <button
          type="submit"
          :disabled="submitting"
          class="min-h-[44px] w-full rounded-xl bg-blue-600 px-4 text-sm font-semibold text-white hover:bg-blue-700 disabled:opacity-60"
        >
          {{ submitting ? 'Đang tạo tài khoản...' : 'Đăng ký' }}
        </button>
      </form>
    </div>
  </div>
</template>

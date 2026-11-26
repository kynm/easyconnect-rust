<script setup lang="ts">
import { ref } from 'vue'
import { useRouter } from 'vue-router'
import { useAuthStore } from '../stores/auth'
import { apiRequest } from '../services/api'

const auth = useAuthStore()
const router = useRouter()

const identifier = ref('')
const password = ref('')
const error = ref<string | null>(null)
const submitting = ref(false)

async function onSubmit() {
  error.value = null
  submitting.value = true
  try {
    const user = await auth.login(identifier.value, password.value)
    if (user.is_admin) {
      await router.push('/admin/dashboard')
      return
    }
    const target =
      user.active_workspace_role === 'teacher' ? '/teacher/dashboard' : '/student/dashboard'
    await router.push(target)
  } catch (e: unknown) {
    error.value = e instanceof Error ? e.message : 'Đăng nhập thất bại.'
  } finally {
    submitting.value = false
  }
}

async function onGoogleLogin() {
  error.value = null
  try {
    const res = await apiRequest<{ authorization_url: string }>('/api/v1/auth/google/url')
    window.location.href = res.authorization_url
  } catch (e: unknown) {
    error.value = e instanceof Error ? e.message : 'Google OAuth chưa sẵn sàng trên môi trường này.'
  }
}
</script>

<template>
  <div class="flex min-h-screen items-center justify-center bg-slate-50 px-4 py-10">
    <div class="w-full max-w-md rounded-2xl border border-slate-200 bg-white p-6 shadow-sm sm:p-8">
      <div class="mb-6 flex flex-col items-center text-center">
        <img src="/images/logo-ui.webp" alt="EasyConnect" class="h-12 w-auto" />
        <h1 class="mt-3 text-xl font-bold text-slate-900">Đăng nhập EasyConnect</h1>
        <p class="mt-1 text-sm text-slate-500">Sử dụng Tên đăng nhập, Email hoặc Google</p>
      </div>

      <div
        v-if="error"
        class="mb-4 rounded-xl border border-red-200 bg-red-50 px-4 py-3 text-sm text-red-700"
      >
        {{ error }}
      </div>

      <form class="space-y-4" @submit.prevent="onSubmit">
        <div>
          <label class="mb-1.5 block text-sm font-medium text-slate-700" for="identifier">
            Tên đăng nhập hoặc Email
          </label>
          <input
            id="identifier"
            v-model="identifier"
            type="text"
            required
            autocomplete="username"
            class="min-h-[44px] w-full rounded-xl border border-slate-300 px-3.5 text-sm focus:border-blue-600 focus:outline-none focus:ring-2 focus:ring-blue-100"
          />
        </div>

        <div>
          <div class="mb-1.5 flex items-center justify-between">
            <label class="text-sm font-medium text-slate-700" for="password">Mật khẩu</label>
            <router-link to="/recover-account" class="text-xs font-semibold text-blue-600 hover:underline">
              Quên mật khẩu?
            </router-link>
          </div>
          <input
            id="password"
            v-model="password"
            type="password"
            required
            autocomplete="current-password"
            class="min-h-[44px] w-full rounded-xl border border-slate-300 px-3.5 text-sm focus:border-blue-600 focus:outline-none focus:ring-2 focus:ring-blue-100"
          />
        </div>

        <button
          type="submit"
          :disabled="submitting"
          class="min-h-[44px] w-full rounded-xl bg-blue-600 px-4 text-sm font-semibold text-white hover:bg-blue-700 disabled:opacity-60"
        >
          {{ submitting ? 'Đang đăng nhập...' : 'Đăng nhập' }}
        </button>
      </form>

      <div class="my-4 flex items-center gap-3 text-xs text-slate-400">
        <div class="h-px flex-1 bg-slate-200" />
        <span>hoặc</span>
        <div class="h-px flex-1 bg-slate-200" />
      </div>

      <button
        type="button"
        class="min-h-[44px] w-full rounded-xl border border-slate-300 bg-white px-4 text-sm font-semibold text-slate-700 hover:bg-slate-50"
        @click="onGoogleLogin"
      >
        Đăng nhập với Google
      </button>

      <p class="mt-5 text-center text-sm text-slate-600">
        Chưa có tài khoản?
        <router-link to="/register" class="font-semibold text-blue-600 hover:underline">
          Đăng ký ngay
        </router-link>
      </p>
    </div>
  </div>
</template>

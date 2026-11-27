<script setup lang="ts">
import { ref } from 'vue'
import { useRouter } from 'vue-router'
import { useAuthStore } from '../stores/auth'

const auth = useAuthStore()
const router = useRouter()
const identifier = ref('')
const password = ref('')
const remember = ref(false)
const error = ref<string | null>(null)
const submitting = ref(false)

async function onSubmit() {
  error.value = null
  submitting.value = true
  try {
    await auth.login(identifier.value, password.value, true, remember.value)
    await router.push('/admin/dashboard')
  } catch (e: unknown) {
    error.value = e instanceof Error ? e.message : 'Đăng nhập quản trị thất bại.'
  } finally {
    submitting.value = false
  }
}
</script>

<template>
  <main class="ec-public-copy flex min-h-screen items-center justify-center bg-slate-950 p-4 text-slate-100">
    <div class="w-full max-w-md">
      <header class="mb-8 text-center">
        <span class="mb-3 inline-grid h-12 w-12 place-items-center rounded-xl bg-blue-600 text-xl font-black text-white shadow-lg shadow-blue-600/30" aria-hidden="true">EC</span>
        <h1 class="text-xl font-extrabold tracking-tight text-white">EasyConnect Super Admin</h1>
        <p class="mt-1 text-xs text-slate-400">Cổng điều hành &amp; Quản trị dịch vụ SaaS EasyConnect</p>
      </header>
      <div class="rounded-2xl border border-slate-800 bg-slate-900 p-6 shadow-2xl sm:p-8">
        <p v-if="error" role="alert" class="mb-5 rounded-xl border border-rose-800 bg-rose-950/60 p-3 text-xs text-rose-300">{{ error }}</p>
        <form class="space-y-4" @submit.prevent="onSubmit">
          <div>
            <label for="admin-identifier" class="mb-1.5 block text-xs font-semibold text-slate-300">Email hoặc tên đăng nhập quản trị</label>
            <input id="admin-identifier" v-model="identifier" autocomplete="username" required autofocus
              class="min-h-[44px] w-full rounded-xl border border-slate-700 bg-slate-950 px-3.5 py-2.5 text-xs text-white placeholder-slate-500 focus-visible:ring-2 focus-visible:ring-blue-500"
              placeholder="Email hoặc tên đăng nhập" />
          </div>
          <div>
            <label for="admin-password" class="mb-1.5 block text-xs font-semibold text-slate-300">Mật khẩu xác thực</label>
            <input id="admin-password" v-model="password" type="password" autocomplete="current-password" required
              class="min-h-[44px] w-full rounded-xl border border-slate-700 bg-slate-950 px-3.5 py-2.5 text-xs text-white placeholder-slate-500 focus-visible:ring-2 focus-visible:ring-blue-500"
              placeholder="••••••••••••" />
          </div>
          <label class="flex min-h-[44px] items-center gap-2 text-sm text-slate-300">
            <input v-model="remember" type="checkbox" />
            Ghi nhớ đăng nhập trong 30 ngày
          </label>
          <button type="submit" :disabled="submitting" class="mt-2 flex min-h-[44px] w-full items-center justify-center gap-2 rounded-xl bg-blue-600 px-4 py-2.5 text-xs font-bold text-white shadow-lg shadow-blue-600/25 hover:bg-blue-500 disabled:opacity-60">
            <svg aria-hidden="true" class="h-4 w-4" fill="none" stroke="currentColor" viewBox="0 0 24 24">
              <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M12 15v2m-6 4h12a2 2 0 002-2v-6a2 2 0 00-2-2H6a2 2 0 00-2 2v6a2 2 0 002 2zm10-10V7a4 4 0 00-8 0v4h8z" />
            </svg>
            {{ submitting ? 'Đang xác thực…' : 'Đăng nhập Quản trị' }}
          </button>
        </form>
      </div>
      <p class="mt-6 text-center text-xs">
        <RouterLink to="/" class="text-slate-400 hover:text-white">← Quay lại trang chủ EasyConnect</RouterLink>
      </p>
    </div>
  </main>
</template>

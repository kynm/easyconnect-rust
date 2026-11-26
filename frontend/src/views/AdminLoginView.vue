<script setup lang="ts">
import { ref } from 'vue'
import { useRouter } from 'vue-router'
import { useAuthStore } from '../stores/auth'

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
    await auth.login(identifier.value, password.value, true)
    await router.push('/admin/dashboard')
  } catch (e: unknown) {
    error.value = e instanceof Error ? e.message : 'Đăng nhập quản trị thất bại.'
  } finally {
    submitting.value = false
  }
}
</script>

<template>
  <div class="flex min-h-screen items-center justify-center bg-slate-900 px-4 py-10">
    <div class="w-full max-w-md rounded-2xl border border-slate-700 bg-white p-6 shadow-xl sm:p-8">
      <div class="mb-6 text-center">
        <img src="/images/logo-ui.webp" alt="EasyConnect Admin" class="mx-auto h-10 w-auto" />
        <h1 class="mt-3 text-xl font-extrabold text-slate-900">Cổng Quản trị Hệ thống</h1>
        <p class="mt-1 text-xs text-slate-500">Chỉ dành cho Super Admin / Finance / Support Admin</p>
      </div>

      <div v-if="error" class="mb-4 rounded-xl border border-red-200 bg-red-50 p-3 text-sm text-red-700">{{ error }}</div>

      <form class="space-y-4" @submit.prevent="onSubmit">
        <input v-model="identifier" type="text" required placeholder="Email / Tên đăng nhập Admin" class="min-h-[44px] w-full rounded-xl border border-slate-300 px-3 text-sm" />
        <input v-model="password" type="password" required placeholder="Mật khẩu" class="min-h-[44px] w-full rounded-xl border border-slate-300 px-3 text-sm" />
        <button type="submit" :disabled="submitting" class="min-h-[44px] w-full rounded-xl bg-slate-900 px-4 text-sm font-semibold text-white hover:bg-slate-800">
          {{ submitting ? 'Đang xác thực...' : 'Đăng nhập Quản trị' }}
        </button>
      </form>
    </div>
  </div>
</template>

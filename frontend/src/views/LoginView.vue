<script setup lang="ts">
import { ref } from 'vue'
import { useRoute, useRouter } from 'vue-router'
import { useAuthStore } from '../stores/auth'
import GuestAuthLayout from '../components/GuestAuthLayout.vue'
import AuthField from '../components/AuthField.vue'
import { beginGoogleLogin } from '../services/api'

const auth = useAuthStore()
const router = useRouter()
const route = useRoute()

const identifier = ref('')
const password = ref('')
const remember = ref(false)
const error = ref<string | null>(null)
const submitting = ref(false)
const googlePending = ref(false)

async function onSubmit() {
  error.value = null
  submitting.value = true
  try {
    const user = await auth.login(identifier.value, password.value, false, remember.value)
    const redirect = route.query.redirect
    const safeRedirect = typeof redirect === 'string' && redirect.startsWith('/') && !redirect.startsWith('//')
      ? redirect
      : null
    if (user.is_admin) {
      await router.push(safeRedirect?.startsWith('/admin') ? safeRedirect : '/admin/dashboard')
      return
    }
    if (safeRedirect) {
      const role = user.active_workspace_role
      const allowed =
        (role === 'teacher' && (safeRedirect.startsWith('/teacher/') || safeRedirect === '/teacher' || safeRedirect.startsWith('/account/'))) ||
        (role === 'student' && (safeRedirect.startsWith('/student/') || safeRedirect === '/student' || safeRedirect.startsWith('/account/') || /^\/j\/[A-Za-z0-9_-]+$/.test(safeRedirect)))
      if (allowed) {
        await router.push(safeRedirect)
        return
      }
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
  googlePending.value = true
  try {
    await beginGoogleLogin()
  } catch (e: unknown) {
    error.value = e instanceof Error ? e.message : 'Google OAuth chưa sẵn sàng trên môi trường này.'
  } finally {
    googlePending.value = false
  }
}
</script>

<template>
  <GuestAuthLayout heading="EasyConnect" subtitle="Nền tảng quản lý lớp học" show-install-link>
    <p v-if="error" role="alert" class="mb-4 rounded-xl border border-red-200 bg-red-50 p-3.5 text-xs text-red-700 sm:mb-5 sm:p-4 sm:text-sm">{{ error }}</p>
    <form class="space-y-4" @submit.prevent="onSubmit">
      <AuthField id="identifier" v-model="identifier" label="Tên đăng nhập hoặc Email" placeholder="Tên đăng nhập hoặc email đã xác minh" autocomplete="username" autofocus required />
      <AuthField id="password" v-model="password" label="Mật khẩu" type="password" placeholder="••••••••" autocomplete="current-password" required />
      <label class="flex min-h-[44px] items-center gap-2 text-sm text-slate-700">
        <input v-model="remember" type="checkbox" />
        Ghi nhớ đăng nhập trong 30 ngày
      </label>
      <button type="submit" :disabled="submitting" class="ec-auth-submit">
        {{ submitting ? 'Đang đăng nhập...' : 'Đăng nhập' }}
      </button>
    </form>
    <p class="mt-4 text-sm">
      <RouterLink to="/recover-account" class="text-blue-600">Quên mật khẩu / Khôi phục tài khoản</RouterLink>
    </p>
    <div class="relative mt-5 sm:mt-6">
      <div class="absolute inset-0 flex items-center" aria-hidden="true"><div class="w-full border-t border-slate-200" /></div>
      <div class="relative flex justify-center text-xs"><span class="bg-white px-3 font-medium text-slate-500">Hoặc tiếp tục với</span></div>
    </div>
    <button type="button" :disabled="googlePending" class="mt-5 flex min-h-[44px] w-full items-center justify-center rounded-xl border border-slate-300 bg-white px-4 py-2.5 text-sm font-semibold text-slate-700 shadow-sm hover:bg-slate-50 focus-visible:ring-2 focus-visible:ring-blue-500 disabled:opacity-60 sm:mt-6" @click="onGoogleLogin">
      <svg class="w-5 h-5 mr-3 shrink-0" aria-hidden="true" viewBox="0 0 24 24">
                            <path fill="#4285F4" d="M22.56 12.25c0-.78-.07-1.53-.2-2.25H12v4.26h5.92c-.26 1.37-1.04 2.53-2.21 3.31v2.77h3.57c2.08-1.92 3.28-4.74 3.28-8.09z"/>
                            <path fill="#34A853" d="M12 23c2.97 0 5.46-.98 7.28-2.66l-3.57-2.77c-.98.66-2.23 1.06-3.71 1.06-2.86 0-5.29-1.93-6.16-4.53H2.18v2.84C3.99 20.53 7.7 23 12 23z"/>
                            <path fill="#FBBC05" d="M5.84 14.09c-.22-.66-.35-1.36-.35-2.09s.13-1.43.35-2.09V7.06H2.18C1.43 8.55 1 10.22 1 12s.43 3.45 1.18 4.94l2.85-2.22.81-.63z"/>
                            <path fill="#EA4335" d="M12 5.38c1.62 0 3.06.56 4.21 1.64l3.15-3.15C17.45 2.09 14.97 1 12 1 7.7 1 3.99 3.47 2.18 7.06l3.66 2.84c.87-2.6 3.3-4.52 6.16-4.52z"/>
                        </svg>
      <span>Đăng nhập bằng Google</span>
    </button>
    <p class="mt-5 border-t border-slate-100 pt-4 text-center text-xs text-slate-600 sm:mt-6">
      Chưa có tài khoản?
      <RouterLink to="/register" class="ml-1 inline-block min-h-[36px] py-1 font-bold text-blue-600 hover:text-blue-500">Đăng ký tài khoản mới ngay</RouterLink>
    </p>
    <div class="mt-4 border-t border-slate-100 pt-3 text-center">
      <RouterLink to="/huong-dan-cai-dat" class="inline-flex min-h-[36px] items-center gap-1.5 py-1 text-xs font-semibold text-slate-600 hover:text-blue-600">
        <svg class="h-4 w-4 text-blue-600" fill="none" stroke="currentColor" viewBox="0 0 24 24" aria-hidden="true">
          <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M12 18h.01M7 2h10a2 2 0 0 1 2 2v16a2 2 0 0 1-2 2H7a2 2 0 0 1-2-2V4a2 2 0 0 1 2-2Z" />
        </svg>
        <span>Cài EasyConnect lên điện thoại</span>
        <span class="rounded-full border border-blue-200 bg-blue-50 px-1.5 py-0.5 text-[10px] font-bold text-blue-700">Web App</span>
      </RouterLink>
    </div>
  </GuestAuthLayout>
</template>

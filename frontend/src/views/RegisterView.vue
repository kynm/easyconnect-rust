<script setup lang="ts">
import { ref } from 'vue'
import { useRouter } from 'vue-router'
import GuestAuthLayout from '../components/GuestAuthLayout.vue'
import AuthField from '../components/AuthField.vue'
import { beginGoogleLogin } from '../services/api'
import { useAuthStore } from '../stores/auth'

const auth = useAuthStore()
const router = useRouter()

const name = ref('')
const username = ref('')
const email = ref('')
const password = ref('')
const confirmation = ref('')
const role = ref<'TEACHER' | 'STUDENT'>('TEACHER')
const error = ref<string | null>(null)
const submitting = ref(false)
const googlePending = ref(false)
const recoveryCode = ref<string | null>(null)

async function onSubmit() {
  error.value = null
  if (password.value !== confirmation.value) {
    error.value = 'Mật khẩu xác nhận không khớp.'
    return
  }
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
  <GuestAuthLayout heading="Tạo tài khoản EasyConnect" subtitle="Đăng ký miễn phí không cần thông qua tài khoản Google">
    <p v-if="error" role="alert" class="mb-4 rounded-xl border border-red-200 bg-red-50 p-3.5 text-xs text-red-700 sm:mb-5 sm:p-4 sm:text-sm">{{ error }}</p>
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
    <template v-else>
      <form class="space-y-4" @submit.prevent="onSubmit">
        <fieldset>
          <legend class="mb-2 text-xs font-bold uppercase tracking-wider text-slate-600">
            Bạn tham gia với tư cách gì? <span class="text-red-500">*</span>
          </legend>
          <div class="grid grid-cols-2 gap-2.5 sm:gap-3">
            <label :class="role === 'TEACHER' ? 'border-blue-600 bg-blue-50/50 text-blue-900 ring-2 ring-blue-600/20' : 'border-slate-200 bg-white text-slate-700 hover:border-slate-300'"
              class="focus-within:ring-2 focus-within:ring-offset-2 cursor-pointer relative flex flex-col items-center justify-center p-3 rounded-xl border text-center transition min-h-[72px]">
              <input type="radio" name="role" value="TEACHER" v-model="role" class="sr-only" required>
              <svg aria-hidden="true" class="w-5 sm:w-6 h-5 sm:h-6 mb-1 text-blue-600" fill="none" stroke="currentColor" viewBox="0 0 24 24">
                <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M19 20H5a2 2 0 01-2-2V6a2 2 0 012-2h10a2 2 0 012 2v1m2 13a2 2 0 01-2-2V7m2 13a2 2 0 002-2V9a2 2 0 00-2-2h-2m-4-3H9M7 16h6M7 8h6v4H7V8z"/>
              </svg>
              <span class="text-xs sm:text-sm font-bold">Giáo viên</span>
              <span class="text-[10px] sm:text-[11px] text-slate-500 mt-0.5">Tạo lớp & đề thi</span>
            </label>

            <label :class="role === 'STUDENT' ? 'border-emerald-600 bg-emerald-50/50 text-emerald-900 ring-2 ring-emerald-600/20' : 'border-slate-200 bg-white text-slate-700 hover:border-slate-300'"
              class="focus-within:ring-2 focus-within:ring-offset-2 cursor-pointer relative flex flex-col items-center justify-center p-3 rounded-xl border text-center transition min-h-[72px]">
              <input type="radio" name="role" value="STUDENT" v-model="role" class="sr-only">
              <svg aria-hidden="true" class="w-5 sm:w-6 h-5 sm:h-6 mb-1 text-emerald-600" fill="none" stroke="currentColor" viewBox="0 0 24 24">
                <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M12 14l9-5-9-5-9 5 9 5zm0 0l6.16-3.422a12.083 12.083 0 01.665 6.479A11.952 11.952 0 0012 20.055a11.952 11.952 0 00-6.824-2.998 12.078 12.078 0 01.665-6.479L12 14zm-4 6v-7.5l4-2.222"/>
              </svg>
              <span class="text-xs sm:text-sm font-bold">Học sinh</span>
              <span class="text-[10px] sm:text-[11px] text-slate-500 mt-0.5">Làm bài & vào lớp</span>
            </label>
          </div>
        </fieldset>
        <AuthField id="name" v-model="name" label="Họ và tên *" autocomplete="name" autofocus required />
        <AuthField id="username" v-model="username" label="Tên đăng nhập *" hint="4–30 ký tự: chữ Latin không dấu, số, dấu chấm, gạch dưới. Không phân biệt hoa thường." autocomplete="username" minlength="4" maxlength="30" pattern="[A-Za-z0-9._]{4,30}" required />
        <AuthField id="email" v-model="email" label="Email (không bắt buộc)" type="email" autocomplete="email" placeholder="name@example.com" />
        <AuthField id="password" v-model="password" label="Mật khẩu *" type="password" minlength="8" autocomplete="new-password" placeholder="Tối thiểu 8 ký tự" required />
        <AuthField id="password_confirmation" v-model="confirmation" label="Nhập lại mật khẩu *" type="password" minlength="8" autocomplete="new-password" required />
        <div class="pt-2">
          <button type="submit" :disabled="submitting" class="ec-auth-submit">
            {{ submitting ? 'Đang tạo tài khoản...' : 'Đăng ký tài khoản' }}
          </button>
        </div>
      </form>
    <div class="relative mt-5 sm:mt-6">
      <div class="absolute inset-0 flex items-center" aria-hidden="true"><div class="w-full border-t border-slate-200" /></div>
      <div class="relative flex justify-center text-xs"><span class="bg-white px-3 font-medium text-slate-500">Hoặc</span></div>
    </div>
    <button type="button" :disabled="googlePending" class="mt-5 flex min-h-[44px] w-full items-center justify-center rounded-xl border border-slate-300 bg-white px-4 py-2.5 text-sm font-semibold text-slate-700 shadow-sm hover:bg-slate-50 focus-visible:ring-2 focus-visible:ring-blue-500 disabled:opacity-60 sm:mt-6" @click="onGoogleLogin">
      <svg class="w-5 h-5 mr-3 shrink-0" aria-hidden="true" viewBox="0 0 24 24">
                            <path fill="#4285F4" d="M22.56 12.25c0-.78-.07-1.53-.2-2.25H12v4.26h5.92c-.26 1.37-1.04 2.53-2.21 3.31v2.77h3.57c2.08-1.92 3.28-4.74 3.28-8.09z"/>
                            <path fill="#34A853" d="M12 23c2.97 0 5.46-.98 7.28-2.66l-3.57-2.77c-.98.66-2.23 1.06-3.71 1.06-2.86 0-5.29-1.93-6.16-4.53H2.18v2.84C3.99 20.53 7.7 23 12 23z"/>
                            <path fill="#FBBC05" d="M5.84 14.09c-.22-.66-.35-1.36-.35-2.09s.13-1.43.35-2.09V7.06H2.18C1.43 8.55 1 10.22 1 12s.43 3.45 1.18 4.94l2.85-2.22.81-.63z"/>
                            <path fill="#EA4335" d="M12 5.38c1.62 0 3.06.56 4.21 1.64l3.15-3.15C17.45 2.09 14.97 1 12 1 7.7 1 3.99 3.47 2.18 7.06l3.66 2.84c.87-2.6 3.3-4.52 6.16-4.52z"/>
                        </svg>
      <span>Đăng ký bằng Google</span>
    </button>
      <p class="mt-5 text-center text-xs text-slate-600 sm:mt-6">
        Đã có tài khoản?
        <RouterLink to="/login" class="ml-1 inline-block min-h-[36px] py-1 font-bold text-blue-600 hover:text-blue-500">Đăng nhập ngay</RouterLink>
      </p>
    </template>
  </GuestAuthLayout>
</template>

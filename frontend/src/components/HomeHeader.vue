<script setup lang="ts">
import { ref } from 'vue'
import { beginGoogleLogin } from '../services/api'

const mobileMenuOpen = ref(false)
const mobileToggle = ref<HTMLButtonElement>()
const googleError = ref('')
const googlePending = ref(false)

function closeMobileMenu() {
  if (mobileMenuOpen.value) {
    mobileMenuOpen.value = false
    mobileToggle.value?.focus()
  }
}

async function loginWithGoogle() {
  googleError.value = ''
  googlePending.value = true
  try {
    await beginGoogleLogin()
  } catch (error: unknown) {
    googleError.value = error instanceof Error ? error.message : 'Không thể đăng nhập bằng Google.'
  } finally {
    googlePending.value = false
  }
}
</script>

<template>
  <header class="bg-white/95 backdrop-blur-md border-b border-slate-200/80 sticky top-0 z-50 transition-all duration-200" id="main-header" @keydown.esc="closeMobileMenu">
        <div class="ec-home-header max-w-7xl mx-auto px-4 sm:px-6 lg:px-8 h-16 sm:h-20 flex items-center justify-between">

            <RouterLink to="/" class="flex items-center gap-3 group focus:outline-none focus-visible:ring-2 focus-visible:ring-blue-600 rounded-xl" aria-label="EasyConnect - Trang chủ">
                <img src="/images/logo-ui.webp" alt="EasyConnect Logo" class="h-8 sm:h-9 w-auto object-contain transition-transform group-hover:scale-105" width="36" height="36">
                <div class="flex flex-col">
                    <span class="text-xl sm:text-2xl font-black text-slate-900 tracking-tight leading-none">EasyConnect</span>
                    <span class="text-[9px] sm:text-[10px] font-bold text-blue-600 tracking-wider uppercase mt-1">NỀN TẢNG QUẢN LÝ LỚP HỌC</span>
                </div>
            </RouterLink>

            <nav class="hidden lg:flex items-center space-x-7 text-sm font-semibold text-slate-600" aria-label="Điều hướng chính">
                <RouterLink to="/" class="ec-active text-blue-600 font-bold transition-colors" aria-current="page">Trang chủ</RouterLink>
                <RouterLink to="/tinh-nang" class="hover:text-blue-600 transition-colors">Tính năng</RouterLink>
                <RouterLink to="/hoc-sinh" class="hover:text-blue-600 transition-colors">Dành cho học sinh</RouterLink>
                <RouterLink to="/huong-dan" class="hover:text-blue-600 transition-colors">Hướng dẫn</RouterLink>
                <RouterLink to="/pricing" class="hover:text-blue-600 transition-colors">Bảng giá</RouterLink>
                <RouterLink to="/gioi-thieu" class="hover:text-blue-600 transition-colors">Giới thiệu</RouterLink>
                <a href="#faq" class="hover:text-blue-600 transition-colors">Hỏi đáp</a>
            </nav>

            <div class="flex items-center gap-3">

                    <button type="button" :disabled="googlePending" @click="loginWithGoogle" class="hidden sm:inline-flex items-center gap-2 px-3.5 py-2 text-xs sm:text-sm font-semibold text-slate-700 bg-white hover:bg-slate-50 border border-slate-300 rounded-xl shadow-xs transition-all hover:border-slate-400 hover:text-slate-900 focus:outline-none focus-visible:ring-2 focus-visible:ring-blue-600">
                        <svg class="w-4 h-4 shrink-0" viewBox="0 0 24 24" aria-hidden="true">
                            <path fill="#4285F4" d="M22.56 12.25c0-.78-.07-1.53-.2-2.25H12v4.26h5.92c-.26 1.37-1.04 2.53-2.21 3.31v2.77h3.57c2.08-1.92 3.28-4.74 3.28-8.09z"/>
                            <path fill="#34A853" d="M12 23c2.97 0 5.46-.98 7.28-2.66l-3.57-2.77c-.98.66-2.23 1.06-3.71 1.06-2.86 0-5.29-1.93-6.16-4.53H2.18v2.84C3.99 20.53 7.7 23 12 23z"/>
                            <path fill="#FBBC05" d="M5.84 14.09c-.22-.66-.35-1.36-.35-2.09s.13-1.43.35-2.09V7.06H2.18C1.43 8.55 1 10.22 1 12s.43 3.45 1.18 4.94l2.85-2.22.81-.63z"/>
                            <path fill="#EA4335" d="M12 5.38c1.62 0 3.06.56 4.21 1.64l3.15-3.15C17.45 2.09 14.97 1 12 1 7.7 1 3.99 3.47 2.18 7.06l3.66 2.84c.87-2.6 3.3-4.52 6.16-4.52z"/>
                        </svg>
                        <span>Đăng nhập với Google</span>
                    </button>
                    <RouterLink to="/login" class="inline-flex items-center px-4 py-2 sm:px-5 sm:py-2.5 text-xs sm:text-sm font-bold rounded-xl text-white bg-blue-600 hover:bg-blue-700 transition-all shadow-md shadow-blue-500/20 hover:scale-[1.02]">
                        <span>Bắt đầu ngay</span>
                        <svg class="w-4 h-4 ml-1.5" fill="none" stroke="currentColor" viewBox="0 0 24 24"><path stroke-linecap="round" stroke-linejoin="round" stroke-width="2.5" d="M14 5l7 7m0 0l-7 7m7-7H3"/></svg>
                    </RouterLink>

                <button ref="mobileToggle" type="button" @click="mobileMenuOpen = !mobileMenuOpen" class="lg:hidden p-2 rounded-xl text-slate-600 hover:text-slate-900 hover:bg-slate-100 focus:outline-none" :aria-label="mobileMenuOpen ? 'Đóng menu điều hướng' : 'Mở menu điều hướng'" :aria-expanded="mobileMenuOpen" aria-controls="public-mobile-navigation">
                    <svg v-if="!mobileMenuOpen" class="w-6 h-6" fill="none" stroke="currentColor" viewBox="0 0 24 24"><path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M4 6h16M4 12h16M4 18h16"/></svg>
                    <svg v-else class="w-6 h-6" fill="none" stroke="currentColor" viewBox="0 0 24 24"><path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M6 18L18 6M6 6l12 12"/></svg>
                </button>
            </div>
        </div>

        <div v-if="mobileMenuOpen" id="public-mobile-navigation" class="lg:hidden bg-white border-b border-slate-200 px-4 pt-3 pb-6 space-y-3">
            <RouterLink to="/" class="block px-3 py-2 rounded-xl text-base font-bold text-blue-600 bg-blue-50">Trang chủ</RouterLink>
            <RouterLink to="/tinh-nang" class="block px-3 py-2 rounded-xl text-base font-semibold text-slate-700 hover:bg-slate-50">Tính năng</RouterLink>
            <RouterLink to="/hoc-sinh" class="block px-3 py-2 rounded-xl text-base font-semibold text-slate-700 hover:bg-slate-50">Dành cho học sinh</RouterLink>
            <RouterLink to="/huong-dan" class="block px-3 py-2 rounded-xl text-base font-semibold text-slate-700 hover:bg-slate-50">Hướng dẫn sử dụng</RouterLink>
            <RouterLink to="/huong-dan-cai-dat" class="flex items-center justify-between px-3 py-2 rounded-xl text-base font-semibold text-slate-700 hover:bg-slate-50">
                <span>Cài EasyConnect lên điện thoại</span>
                <span class="text-[10px] font-bold px-2 py-0.5 rounded-full bg-blue-100 text-blue-700">Web App</span>
            </RouterLink>
            <RouterLink to="/pricing" class="block px-3 py-2 rounded-xl text-base font-semibold text-slate-700 hover:bg-slate-50">Bảng giá dịch vụ</RouterLink>
            <RouterLink to="/gioi-thieu" class="block px-3 py-2 rounded-xl text-base font-semibold text-slate-700 hover:bg-slate-50">Giới thiệu EasyConnect</RouterLink>
            <a href="#faq" @click="mobileMenuOpen = false" class="block px-3 py-2 rounded-xl text-base font-semibold text-slate-700 hover:bg-slate-50">Hỏi đáp (FAQ)</a>

            <div class="pt-3 border-t border-slate-100 space-y-2">
              <RouterLink to="/login" class="flex min-h-[44px] items-center justify-center rounded-xl bg-blue-600 px-4 font-bold text-white hover:bg-blue-700">Bắt đầu ngay</RouterLink>
                                    <button type="button" :disabled="googlePending" @click="loginWithGoogle" class="flex items-center justify-center gap-2.5 w-full px-4 py-2.5 text-sm font-semibold text-slate-700 bg-white hover:bg-slate-50 border border-slate-300 rounded-xl shadow-xs transition-colors">
                        <svg class="w-4 h-4 shrink-0" viewBox="0 0 24 24" aria-hidden="true">
                            <path fill="#4285F4" d="M22.56 12.25c0-.78-.07-1.53-.2-2.25H12v4.26h5.92c-.26 1.37-1.04 2.53-2.21 3.31v2.77h3.57c2.08-1.92 3.28-4.74 3.28-8.09z"/>
                            <path fill="#34A853" d="M12 23c2.97 0 5.46-.98 7.28-2.66l-3.57-2.77c-.98.66-2.23 1.06-3.71 1.06-2.86 0-5.29-1.93-6.16-4.53H2.18v2.84C3.99 20.53 7.7 23 12 23z"/>
                            <path fill="#FBBC05" d="M5.84 14.09c-.22-.66-.35-1.36-.35-2.09s.13-1.43.35-2.09V7.06H2.18C1.43 8.55 1 10.22 1 12s.43 3.45 1.18 4.94l2.85-2.22.81-.63z"/>
                            <path fill="#EA4335" d="M12 5.38c1.62 0 3.06.56 4.21 1.64l3.15-3.15C17.45 2.09 14.97 1 12 1 7.7 1 3.99 3.47 2.18 7.06l3.66 2.84c.87-2.6 3.3-4.52 6.16-4.52z"/>
                        </svg>
                        <span>Đăng nhập với Google</span>
                    </button>
                            </div>
        </div>
      <p v-if="googleError" role="alert" class="border-t border-red-100 bg-red-50 px-5 py-3 text-center text-sm text-red-700">{{ googleError }}</p>
    </header>
</template>

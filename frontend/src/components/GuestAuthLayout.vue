<script setup lang="ts">
import '../assets/guest-auth.css'

const props = defineProps<{ heading: string; subtitle: string; showInstallLink?: boolean }>()
const legalLinks = [
  { path: '/privacy-policy', label: 'Chính sách bảo mật' },
  { path: '/terms-of-service', label: 'Điều khoản' },
  { path: '/data-deletion', label: 'Xóa dữ liệu' },
  { path: '/support', label: 'Hỗ trợ' }
]
</script>

<template>
  <main class="ec-guest-auth flex min-h-screen flex-col justify-center bg-gradient-to-b from-blue-50/50 via-white to-slate-50 px-3.5 py-6 sm:px-6 sm:py-12 lg:px-8">
    <header class="text-center sm:mx-auto sm:w-full sm:max-w-md">
      <div class="mb-3 flex justify-center sm:mb-4">
        <img src="/images/logo-ui.webp" alt="" class="h-12 w-auto drop-shadow-md transition-transform hover:scale-105 sm:h-16" />
      </div>
      <h1 class="text-2xl font-extrabold tracking-tight text-slate-900 sm:text-3xl">{{ props.heading }}</h1>
      <p class="mt-1 px-4 text-xs text-slate-600 sm:mt-2 sm:text-sm">{{ props.subtitle }}</p>
    </header>
    <div class="mt-6 sm:mx-auto sm:mt-8 sm:w-full sm:max-w-md">
      <div class="rounded-2xl border border-slate-100 bg-white px-4 py-6 shadow-xl shadow-slate-200/50 sm:rounded-3xl sm:px-10 sm:py-8">
        <slot />
      </div>
      <footer class="mt-5 space-y-2 text-center text-[11px] text-slate-500 sm:mt-6 sm:text-xs">
        <nav aria-label="Hỗ trợ và pháp lý" class="flex flex-wrap items-center justify-center gap-x-2.5 gap-y-1">
          <RouterLink to="/" class="hover:text-blue-600">Trang chủ</RouterLink>
          <template v-if="props.showInstallLink">
            <span aria-hidden="true">•</span>
            <RouterLink to="/huong-dan-cai-dat" class="font-medium hover:text-blue-600">Cài lên điện thoại</RouterLink>
          </template>
          <template v-for="link in legalLinks" :key="link.path">
            <span aria-hidden="true">•</span>
            <RouterLink :to="link.path" class="hover:text-blue-600">{{ link.label }}</RouterLink>
          </template>
        </nav>
        <p>© {{ new Date().getFullYear() }} EasyConnect Platform</p>
      </footer>
    </div>
  </main>
</template>

<script setup lang="ts">
import { ref } from 'vue'

const mobileMenuOpen = ref(false)
</script>

<template>
  <div class="flex min-h-screen flex-col bg-slate-50 text-slate-900">
    <header class="sticky top-0 z-30 border-b border-slate-200 bg-white/95 backdrop-blur">
      <div class="mx-auto flex h-16 max-w-6xl items-center justify-between gap-3 px-4">
        <router-link to="/" class="flex items-center gap-2.5">
          <img src="/images/logo-ui.webp" alt="EasyConnect" class="h-9 w-auto" />
          <span class="text-lg font-bold tracking-tight text-blue-600">EasyConnect</span>
        </router-link>

        <nav aria-label="Điều hướng chính" class="hidden items-center gap-4 text-sm font-medium text-slate-700 lg:flex">
          <router-link to="/" class="hover:text-blue-600">Trang chủ</router-link>
          <router-link to="/tinh-nang" class="hover:text-blue-600">Tính năng</router-link>
          <router-link to="/hoc-sinh" class="hover:text-blue-600">Dành cho học sinh</router-link>
          <router-link to="/huong-dan" class="hover:text-blue-600">Hướng dẫn</router-link>
          <router-link to="/pricing" class="hover:text-blue-600">Bảng giá</router-link>
          <router-link to="/gioi-thieu" class="hover:text-blue-600">Giới thiệu</router-link>
          <router-link to="/faq" class="hover:text-blue-600">Hỏi đáp</router-link>
        </nav>

        <div class="flex items-center gap-2">
          <router-link
            to="/register"
            class="hidden min-h-[44px] items-center rounded-xl border border-slate-200 bg-white px-4 text-sm font-semibold text-slate-700 hover:bg-slate-50 sm:inline-flex"
          >
            Đăng ký
          </router-link>
          <router-link
            to="/login"
            class="inline-flex min-h-[44px] items-center rounded-xl bg-blue-600 px-4 text-sm font-semibold text-white hover:bg-blue-700"
          >
            Đăng nhập
          </router-link>
          <button
            type="button"
            class="inline-flex min-h-[44px] min-w-[44px] items-center justify-center rounded-xl border border-slate-200 lg:hidden"
            :aria-label="mobileMenuOpen ? 'Đóng menu điều hướng' : 'Mở menu điều hướng'"
            :aria-expanded="mobileMenuOpen"
            aria-controls="public-mobile-navigation"
            @click="mobileMenuOpen = !mobileMenuOpen"
          >
            ☰
          </button>
        </div>
      </div>

      <nav v-show="mobileMenuOpen" id="public-mobile-navigation" aria-label="Điều hướng chính" class="border-t border-slate-200 bg-white px-4 py-3 lg:hidden">
        <div class="flex flex-col gap-1 text-sm font-medium">
          <router-link to="/" class="rounded-lg px-3 py-2.5 hover:bg-slate-50" @click="mobileMenuOpen = false">Trang chủ</router-link>
          <router-link to="/tinh-nang" class="rounded-lg px-3 py-2.5 hover:bg-slate-50" @click="mobileMenuOpen = false">Tính năng</router-link>
          <router-link to="/hoc-sinh" class="rounded-lg px-3 py-2.5 hover:bg-slate-50" @click="mobileMenuOpen = false">Dành cho học sinh</router-link>
          <router-link to="/huong-dan" class="rounded-lg px-3 py-2.5 hover:bg-slate-50" @click="mobileMenuOpen = false">Hướng dẫn</router-link>
          <router-link to="/huong-dan-cai-dat" class="rounded-lg px-3 py-2.5 hover:bg-slate-50" @click="mobileMenuOpen = false">Cài EasyConnect lên điện thoại</router-link>
          <router-link to="/pricing" class="rounded-lg px-3 py-2.5 hover:bg-slate-50" @click="mobileMenuOpen = false">Bảng giá</router-link>
          <router-link to="/gioi-thieu" class="rounded-lg px-3 py-2.5 hover:bg-slate-50" @click="mobileMenuOpen = false">Giới thiệu</router-link>
          <router-link to="/faq" class="rounded-lg px-3 py-2.5 hover:bg-slate-50" @click="mobileMenuOpen = false">Hỏi đáp</router-link>
          <router-link to="/register" class="rounded-lg px-3 py-2.5 font-semibold text-blue-600 hover:bg-blue-50" @click="mobileMenuOpen = false">Đăng ký tài khoản</router-link>
        </div>
      </nav>
    </header>

    <main class="flex-1">
      <slot />
    </main>

    <footer class="border-t border-slate-200 bg-white py-10 text-sm text-slate-600">
      <div class="mx-auto grid max-w-6xl grid-cols-1 gap-8 px-4 sm:grid-cols-2 lg:grid-cols-4">
        <div>
          <div class="flex items-center gap-2">
            <img src="/images/logo-ui.webp" alt="EasyConnect" class="h-8 w-auto" />
            <span class="font-bold text-blue-600">EasyConnect</span>
          </div>
          <p class="mt-3 text-xs leading-relaxed text-slate-500">
            Nền tảng quản lý lớp học, học liệu, bài tập và kiểm tra trực tuyến độc lập dành cho giáo viên và học sinh.
          </p>
        </div>

        <div>
          <h3 class="font-bold text-slate-900">Nền tảng</h3>
          <ul class="mt-3 space-y-2 text-xs">
            <li><router-link to="/tinh-nang" class="hover:text-blue-600">Tính năng cốt lõi</router-link></li>
            <li><router-link to="/hoc-sinh" class="hover:text-blue-600">Dành cho Học sinh</router-link></li>
            <li><router-link to="/trung-tam-giao-duc" class="hover:text-blue-600">Trung tâm giáo dục</router-link></li>
            <li><router-link to="/ket-qua-hoc-tap" class="hover:text-blue-600">Kết quả học tập</router-link></li>
          </ul>
        </div>

        <div>
          <h3 class="font-bold text-slate-900">Tài liệu &amp; Hỗ trợ</h3>
          <ul class="mt-3 space-y-2 text-xs">
            <li><router-link to="/huong-dan" class="hover:text-blue-600">Trung tâm Hướng dẫn</router-link></li>
            <li><router-link to="/huong-dan-cai-dat" class="hover:text-blue-600">Cài đặt lên điện thoại (PWA)</router-link></li>
            <li><router-link to="/faq" class="hover:text-blue-600">Câu hỏi thường gặp</router-link></li>
            <li><router-link to="/support" class="hover:text-blue-600">Liên hệ Hỗ trợ</router-link></li>
          </ul>
        </div>

        <div>
          <h3 class="font-bold text-slate-900">Pháp lý &amp; Bảo mật</h3>
          <ul class="mt-3 space-y-2 text-xs">
            <li><router-link to="/bao-mat" class="hover:text-blue-600">Kiến trúc Bảo mật</router-link></li>
            <li><router-link to="/privacy-policy" class="hover:text-blue-600">Chính sách bảo mật</router-link></li>
            <li><router-link to="/terms-of-service" class="hover:text-blue-600">Điều khoản dịch vụ</router-link></li>
            <li><router-link to="/data-deletion" class="hover:text-blue-600">Yêu cầu xóa dữ liệu</router-link></li>
          </ul>
        </div>
      </div>
      <div class="mx-auto mt-8 max-w-6xl border-t border-slate-100 px-4 pt-6 text-xs text-slate-400">
        © 2026 EasyConnect (connect.easycheck.io.vn). Vận hành độc lập.
      </div>
    </footer>
  </div>
</template>

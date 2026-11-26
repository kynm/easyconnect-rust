<script setup lang="ts">
import { onMounted, ref } from 'vue'
import { apiRequest } from '../services/api'

interface PackageItem {
  code: string
  name: string
  description: string | null
  price_year: string
  max_active_classes: number | null
  badge: string | null
}

const packages = ref<PackageItem[]>([])

onMounted(async () => {
  packages.value = await apiRequest<PackageItem[]>('/api/v1/packages').catch(() => [])
})
</script>

<template>
  <div class="min-h-screen bg-slate-50">
    <header class="sticky top-0 z-30 border-b border-slate-200 bg-white/95 backdrop-blur">
      <div class="mx-auto flex h-16 max-w-6xl items-center justify-between px-4">
        <router-link to="/" class="flex items-center gap-2.5">
          <img src="/images/logo-ui.webp" alt="EasyConnect" class="h-9 w-auto" />
          <span class="text-lg font-bold text-blue-600">EasyConnect</span>
        </router-link>
        <router-link
          to="/login"
          class="inline-flex min-h-[44px] items-center rounded-xl bg-blue-600 px-5 text-sm font-semibold text-white hover:bg-blue-700"
        >
          Đăng nhập
        </router-link>
      </div>
    </header>

    <main class="mx-auto max-w-6xl px-4 py-10">
      <h1 class="text-center text-2xl font-extrabold text-slate-900 sm:text-3xl">
        Bảng giá gói dịch vụ EasyConnect
      </h1>
      <p class="mt-2 text-center text-sm text-slate-600">
        Dữ liệu gói cước trực tiếp từ hệ thống, hỗ trợ thanh toán VietQR minh bạch
      </p>

      <div class="mt-8 grid grid-cols-1 gap-5 sm:grid-cols-2 lg:grid-cols-4">
        <article
          v-for="pkg in packages"
          :key="pkg.code"
          class="flex flex-col justify-between rounded-2xl border border-slate-200 bg-white p-6 shadow-sm"
        >
          <div>
            <div class="flex items-center justify-between">
              <h2 class="text-lg font-bold text-slate-900">{{ pkg.name }}</h2>
              <span
                v-if="pkg.badge"
                class="rounded-full bg-blue-50 px-2.5 py-0.5 text-xs font-semibold text-blue-700"
              >
                {{ pkg.badge }}
              </span>
            </div>
            <p class="mt-3 text-2xl font-extrabold text-blue-600">
              {{ Number(pkg.price_year).toLocaleString('vi-VN') }} đ/năm
            </p>
            <p class="mt-2 text-sm text-slate-600">{{ pkg.description || 'Đầy đủ tính năng giảng dạy.' }}</p>
            <p class="mt-3 text-xs font-semibold text-slate-700">
              Số lớp hoạt động: {{ pkg.max_active_classes ?? 'Không giới hạn' }}
            </p>
          </div>
          <router-link
            to="/register"
            class="mt-6 inline-flex min-h-[44px] w-full items-center justify-center rounded-xl bg-blue-600 text-sm font-semibold text-white hover:bg-blue-700"
          >
            Chọn gói {{ pkg.name }}
          </router-link>
        </article>
      </div>
    </main>
  </div>
</template>

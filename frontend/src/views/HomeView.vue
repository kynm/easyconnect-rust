<script setup lang="ts">
import PublicShell from '../components/PublicShell.vue'
import { CORE_FEATURES } from '../data/publicContent'

const steps = [
  '1. Đăng ký tài khoản',
  '2. Tạo lớp học & Mã 6 ký tự',
  '3. Mời học sinh vào lớp',
  '4. Chia sẻ học liệu Drive',
  '5. Giao bài tập & Lộ trình',
  '6. Thi trực tuyến bảo mật',
  '7. Bảng điểm & Kết quả'
]
</script>

<template>
  <PublicShell>
    <div class="mx-auto max-w-6xl space-y-12 px-4 py-10">
      <section class="ec-banner-gradient grid grid-cols-1 items-center gap-8 rounded-2xl p-6 sm:p-10 lg:grid-cols-2">
        <div>
          <span class="inline-flex rounded-full bg-blue-100 px-3 py-1 text-xs font-bold text-blue-700">
            Nền tảng giáo dục độc lập
          </span>
          <h1 class="mt-4 text-2xl font-extrabold tracking-tight text-slate-900 sm:text-4xl">
            Quản lý lớp học, học liệu &amp; kiểm tra trực tuyến toàn diện
          </h1>
          <p class="mt-4 text-base text-slate-600">
            Số hóa toàn bộ quy trình giảng dạy: lớp học trực tuyến, bài tập về nhà, ngân hàng câu hỏi,
            đề kiểm tra với đồng hồ máy chủ và lưu trữ Google Drive cá nhân.
          </p>
          <div class="mt-6 flex flex-wrap gap-3">
            <router-link
              to="/register"
              class="inline-flex min-h-[44px] items-center rounded-xl bg-blue-600 px-6 text-sm font-semibold text-white shadow-sm hover:bg-blue-700"
            >
              Bắt đầu miễn phí
            </router-link>
            <router-link
              to="/tinh-nang"
              class="inline-flex min-h-[44px] items-center rounded-xl border border-slate-200 bg-white px-5 text-sm font-semibold text-slate-700 hover:bg-slate-50"
            >
              Xem tính năng
            </router-link>
          </div>
        </div>
        <div class="flex justify-center">
          <img
            src="/images/hero-composition.webp"
            alt="Giao diện EasyConnect trên máy tính và điện thoại"
            class="max-h-72 w-auto rounded-xl object-contain"
          />
        </div>
      </section>

      <section>
        <h2 class="text-xl font-extrabold text-slate-900 sm:text-2xl">6 Năng lực cốt lõi</h2>
        <div class="mt-5 grid grid-cols-1 gap-4 sm:grid-cols-2 lg:grid-cols-3">
          <article
            v-for="item in CORE_FEATURES.slice(0, 6)"
            :key="item.id"
            class="rounded-2xl border border-slate-200 bg-white p-5 shadow-sm"
          >
            <h3 class="font-bold text-slate-900">{{ item.title }}</h3>
            <p class="mt-2 text-sm text-slate-600">{{ item.description }}</p>
          </article>
        </div>
      </section>

      <section id="qua-trinh-hoc" class="rounded-2xl border border-slate-200 bg-white p-6 shadow-sm sm:p-8">
        <h2 class="text-xl font-extrabold text-slate-900">Quy trình giảng dạy &amp; học tập trên EasyConnect</h2>
        <div class="mt-5 grid grid-cols-2 gap-3 sm:grid-cols-4 lg:grid-cols-7">
          <div
            v-for="step in steps"
            :key="step"
            class="rounded-xl border border-blue-100 bg-blue-50/60 p-3 text-center text-xs font-semibold text-blue-900"
          >
            {{ step }}
          </div>
        </div>
      </section>
    </div>
  </PublicShell>
</template>

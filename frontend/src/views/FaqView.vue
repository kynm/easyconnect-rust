<script setup lang="ts">
import FaqAccordion from '../components/FaqAccordion.vue'
import { STANDALONE_FAQS } from '../data/publicContent'
</script>

<template>
  <div class="faq-page">
    <div class="border-b border-slate-200 bg-white py-3">
      <div class="mx-auto flex max-w-5xl flex-wrap items-center justify-between gap-2 px-4 text-xs text-slate-500 sm:px-6 lg:px-8">
        <nav aria-label="Đường dẫn" class="flex items-center gap-2">
          <RouterLink to="/" class="hover:text-blue-600">Trang chủ</RouterLink>
          <span aria-hidden="true">›</span>
          <span aria-current="page" class="font-semibold text-slate-800">Câu hỏi thường gặp</span>
        </nav>
        <RouterLink to="/" class="font-bold text-blue-600 hover:underline">← Về trang chủ</RouterLink>
      </div>
    </div>

    <main class="min-h-screen bg-slate-50 py-12">
      <article class="mx-auto max-w-4xl space-y-10 px-4 sm:px-6 lg:px-8">
        <header class="space-y-4 rounded-3xl border border-slate-200/90 bg-white p-8 text-center shadow-sm sm:p-12">
          <h1 class="text-3xl font-black leading-tight tracking-tight text-slate-900 sm:text-5xl">
            Hỏi đáp thường gặp về EasyConnect
          </h1>
          <p class="mx-auto max-w-2xl text-base leading-relaxed text-slate-600 sm:text-lg">
            Tổng hợp câu trả lời chính xác, trực diện cho các câu hỏi phổ biến nhất của thầy cô, phụ huynh và học sinh khi tìm hiểu về nền tảng.
          </p>
        </header>

        <FaqAccordion :items="STANDALONE_FAQS" group="public-faq" open-first />

        <section class="space-y-3 rounded-3xl border border-slate-200 bg-white p-8 text-center shadow-sm">
          <h2 class="text-lg font-bold text-slate-900">Vẫn còn thắc mắc cần hỗ trợ thêm?</h2>
          <p class="mx-auto max-w-md text-xs text-slate-500 sm:text-sm">
            Đội ngũ hỗ trợ của chúng tôi sẵn sàng giải đáp và hướng dẫn sử dụng chi tiết cho từng trường hợp.
          </p>
          <div class="pt-2">
            <RouterLink to="/support" class="inline-flex items-center rounded-xl bg-blue-600 px-6 py-3 text-sm font-bold text-white shadow-md transition hover:bg-blue-700">
              Liên hệ Trung tâm Hỗ trợ →
            </RouterLink>
          </div>
        </section>
      </article>
    </main>
  </div>
</template>

<style scoped>
.faq-page {
  font-family: 'Plus Jakarta Sans', system-ui, sans-serif;
}
</style>

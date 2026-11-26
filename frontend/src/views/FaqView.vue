<script setup lang="ts">
import { ref } from 'vue'
import PublicShell from '../components/PublicShell.vue'
import { STANDALONE_FAQS } from '../data/publicContent'

const openIndex = ref<number | null>(0)
</script>

<template>
  <PublicShell>
    <div class="mx-auto max-w-4xl space-y-6 px-4 py-10">
      <header class="rounded-2xl border border-slate-200 bg-white p-6 text-center shadow-sm sm:p-10">
        <h1 class="text-2xl font-extrabold text-slate-900 sm:text-3xl">Câu hỏi thường gặp (FAQ)</h1>
        <p class="mt-2 text-sm text-slate-600">
          Giải đáp về lớp học, bài tập, thi trực tuyến, Google Drive và bảo mật trên EasyConnect.
        </p>
      </header>

      <div class="space-y-3">
        <article
          v-for="(item, idx) in STANDALONE_FAQS"
          :key="item.q"
          class="rounded-2xl border border-slate-200 bg-white shadow-sm"
        >
          <button
            type="button"
            class="flex min-h-[52px] w-full items-center justify-between gap-4 px-5 py-4 text-left text-sm font-bold text-slate-900 sm:text-base"
            @click="openIndex = openIndex === idx ? null : idx"
          >
            <span>{{ item.q }}</span>
            <span class="text-blue-600">{{ openIndex === idx ? '−' : '+' }}</span>
          </button>
          <div v-if="openIndex === idx" class="border-t border-slate-100 px-5 py-4 text-sm leading-relaxed text-slate-600">
            {{ item.a }}
          </div>
        </article>
      </div>
    </div>
  </PublicShell>
</template>

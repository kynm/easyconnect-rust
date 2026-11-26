<script setup lang="ts">
import { onMounted, ref } from 'vue'
import { useRoute } from 'vue-router'
import AppShell from '../components/AppShell.vue'
import { apiRequest } from '../services/api'

const route = useRoute()
const pubId = String(route.params.publicId || '')
const stats = ref<any | null>(null)
const loading = ref(true)

onMounted(async () => {
  try {
    stats.value = await apiRequest(`/api/v1/quizzes/${encodeURIComponent(pubId)}/analytics`)
  } finally {
    loading.value = false
  }
})
</script>

<template>
  <AppShell section="teacher">
    <div class="space-y-6">
      <div class="flex flex-wrap items-center justify-between gap-3">
        <div>
          <h1 class="text-2xl font-extrabold text-slate-900">Phân tích phổ điểm bài thi</h1>
          <p v-if="stats" class="text-sm text-slate-600">{{ stats.quiz_title }} · Thang điểm {{ stats.total_score }}</p>
        </div>
        <router-link to="/teacher/quizzes" class="inline-flex min-h-[44px] items-center rounded-xl border border-slate-200 bg-white px-4 text-sm font-semibold text-slate-700">
          ← Danh sách đề
        </router-link>
      </div>

      <div v-if="loading" class="text-sm text-slate-500">Đang phân tích dữ liệu...</div>
      <template v-else-if="stats">
        <div class="grid grid-cols-2 gap-4 lg:grid-cols-4">
          <div class="rounded-2xl border border-slate-200 bg-white p-5">
            <p class="text-xs font-semibold uppercase text-slate-500">Bài đã nộp</p>
            <p class="mt-2 text-2xl font-extrabold text-slate-900">{{ stats.submitted_attempts }}</p>
          </div>
          <div class="rounded-2xl border border-slate-200 bg-white p-5">
            <p class="text-xs font-semibold uppercase text-slate-500">Điểm trung bình</p>
            <p class="mt-2 text-2xl font-extrabold text-blue-600">{{ stats.average_score }}</p>
          </div>
          <div class="rounded-2xl border border-slate-200 bg-white p-5">
            <p class="text-xs font-semibold uppercase text-slate-500">Cao nhất</p>
            <p class="mt-2 text-2xl font-extrabold text-emerald-600">{{ stats.highest_score }}</p>
          </div>
          <div class="rounded-2xl border border-slate-200 bg-white p-5">
            <p class="text-xs font-semibold uppercase text-slate-500">Thấp nhất</p>
            <p class="mt-2 text-2xl font-extrabold text-amber-600">{{ stats.lowest_score }}</p>
          </div>
        </div>

        <section class="rounded-2xl border border-slate-200 bg-white p-6">
          <h2 class="mb-4 text-base font-bold text-slate-900">Phân bố điểm theo mức (%)</h2>
          <div class="grid grid-cols-5 gap-3 text-center text-xs">
            <div class="rounded-xl bg-red-50 p-3"><p class="font-bold text-red-700">&lt; 40%</p><p class="mt-1 text-lg font-extrabold">{{ stats.distribution.under_40 }}</p></div>
            <div class="rounded-xl bg-amber-50 p-3"><p class="font-bold text-amber-700">40–59%</p><p class="mt-1 text-lg font-extrabold">{{ stats.distribution.from_40_to_59 }}</p></div>
            <div class="rounded-xl bg-blue-50 p-3"><p class="font-bold text-blue-700">60–74%</p><p class="mt-1 text-lg font-extrabold">{{ stats.distribution.from_60_to_74 }}</p></div>
            <div class="rounded-xl bg-indigo-50 p-3"><p class="font-bold text-indigo-700">75–89%</p><p class="mt-1 text-lg font-extrabold">{{ stats.distribution.from_75_to_89 }}</p></div>
            <div class="rounded-xl bg-emerald-50 p-3"><p class="font-bold text-emerald-700">90–100%</p><p class="mt-1 text-lg font-extrabold">{{ stats.distribution.above_90 }}</p></div>
          </div>
        </section>

        <section class="rounded-2xl border border-slate-200 bg-white p-6">
          <h2 class="mb-4 text-base font-bold text-slate-900">Tỉ lệ làm đúng từng câu hỏi</h2>
          <div v-for="q in stats.question_breakdown" :key="q.display_order" class="flex items-center justify-between gap-4 border-t border-slate-100 py-2.5 text-sm">
            <span class="truncate font-medium text-slate-800">Câu {{ q.display_order }}: {{ q.content }}</span>
            <span class="shrink-0 font-bold text-blue-600">{{ q.correct_rate_percent }}% ({{ q.correct_count }}/{{ q.answered_count }})</span>
          </div>
        </section>
      </template>
    </div>
  </AppShell>
</template>

<script setup lang="ts">
import { onMounted, ref } from 'vue'
import { useRoute } from 'vue-router'
import AppShell from '../components/AppShell.vue'
import { apiRequest } from '../services/api'

const route = useRoute()
const pubId = String(route.params.publicId || '')
interface Attempt {
  public_id: string
  student_name: string
  class_name: string
  final_score: string
  status: string
  has_written_answers: boolean
}

interface Analytics {
  quiz_title: string
  total_score: string
  submitted_attempts: number
  average_score: number
  highest_score: number
  lowest_score: number
  distribution: Record<string, number>
  question_breakdown: Array<{
    display_order: number
    content: string
    correct_rate_percent: number
    correct_count: number
    answered_count: number
  }>
  recent_attempts: Attempt[]
}

const stats = ref<Analytics | null>(null)
const loading = ref(true)
const error = ref('')
const status = ref('')
const editing = ref<string | null>(null)
const adjustedScore = ref('')
const reason = ref('')
const saving = ref(false)

onMounted(async () => {
  try {
    await loadAnalytics()
  } catch (e) {
    error.value = e instanceof Error ? e.message : 'Không thể tải phổ điểm.'
  } finally {
    loading.value = false
  }
})

async function loadAnalytics() {
  stats.value = await apiRequest<Analytics>(`/api/v1/quizzes/${encodeURIComponent(pubId)}/analytics`)
}

function startAdjustment(attempt: Attempt) {
  editing.value = attempt.public_id
  adjustedScore.value = attempt.final_score
  reason.value = ''
  error.value = ''
  status.value = ''
}

async function saveAdjustment() {
  if (!editing.value || saving.value) return
  saving.value = true
  error.value = ''
  try {
    await apiRequest(`/api/v1/attempts/${encodeURIComponent(editing.value)}/adjust-score`, {
      method: 'POST',
      body: JSON.stringify({ adjusted_score: String(adjustedScore.value), reason: reason.value.trim() })
    })
    editing.value = null
    status.value = 'Đã lưu điểm lượt làm bài.'
    await loadAnalytics()
  } catch (e) {
    error.value = e instanceof Error ? e.message : 'Không thể lưu điểm.'
  } finally {
    saving.value = false
  }
}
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

      <p v-if="error" role="alert" class="rounded-xl bg-red-50 p-3 text-sm text-red-700">{{ error }}</p>
      <p v-if="status" role="status" class="rounded-xl bg-emerald-50 p-3 text-sm text-emerald-800">{{ status }}</p>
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
          <div class="grid grid-cols-2 gap-3 text-center text-xs sm:grid-cols-5">
            <div class="rounded-xl bg-red-50 p-3"><p class="font-bold text-red-700">&lt; 40%</p><p class="mt-1 text-lg font-extrabold">{{ stats.distribution.under_40 }}</p></div>
            <div class="rounded-xl bg-amber-50 p-3"><p class="font-bold text-amber-700">40–59%</p><p class="mt-1 text-lg font-extrabold">{{ stats.distribution.from_40_to_59 }}</p></div>
            <div class="rounded-xl bg-blue-50 p-3"><p class="font-bold text-blue-700">60–74%</p><p class="mt-1 text-lg font-extrabold">{{ stats.distribution.from_60_to_74 }}</p></div>
            <div class="rounded-xl bg-indigo-50 p-3"><p class="font-bold text-indigo-700">75–89%</p><p class="mt-1 text-lg font-extrabold">{{ stats.distribution.from_75_to_89 }}</p></div>
            <div class="rounded-xl bg-emerald-50 p-3"><p class="font-bold text-emerald-700">90–100%</p><p class="mt-1 text-lg font-extrabold">{{ stats.distribution.above_90 }}</p></div>
          </div>
        </section>

        <section class="space-y-3 rounded-2xl border border-slate-200 bg-white p-5">
          <h2 class="text-base font-bold text-slate-900">Lượt làm bài gần đây</h2>
          <p v-if="!stats.recent_attempts.length" class="text-sm text-slate-600">Chưa có bài nộp trong lớp bạn quản lý.</p>
          <article v-for="attempt in stats.recent_attempts" :key="attempt.public_id" class="space-y-3 border-t pt-3">
            <div class="flex flex-wrap items-center justify-between gap-2">
              <p class="break-words text-sm text-slate-800">
                <strong>{{ attempt.student_name }}</strong> · {{ attempt.class_name }} · {{ attempt.final_score }} điểm
              </p>
              <router-link v-if="attempt.has_written_answers" :to="`/teacher/attempts/${attempt.public_id}/grade`"
                class="inline-flex min-h-[44px] items-center rounded-lg border px-3 text-sm font-semibold text-blue-700">Chấm câu viết</router-link>
              <button v-else type="button" class="min-h-[44px] rounded-lg border px-3 text-sm font-semibold text-blue-700" @click="startAdjustment(attempt)">Điều chỉnh điểm</button>
            </div>
            <form v-if="editing === attempt.public_id" class="grid gap-3 sm:grid-cols-2" @submit.prevent="saveAdjustment">
              <label class="grid gap-1 text-sm">
                Điểm sau điều chỉnh
                <input v-model="adjustedScore" type="number" required min="0" :max="Number(stats.total_score)" step="0.01" class="min-h-[44px] rounded-lg border px-3" />
              </label>
              <label class="grid gap-1 text-sm">
                Lý do
                <input v-model="reason" type="text" required minlength="3" maxlength="1000" class="min-h-[44px] rounded-lg border px-3" />
              </label>
              <p class="text-xs text-slate-600 sm:col-span-2">Nếu bài đặt chế độ giáo viên công bố, lưu điểm sẽ công bố kết quả lượt này.</p>
              <div class="flex flex-wrap gap-2 sm:col-span-2">
                <button type="button" :disabled="saving" class="min-h-[44px] rounded-lg border px-3 text-sm" @click="editing = null">Hủy</button>
                <button type="submit" :disabled="saving" class="min-h-[44px] rounded-lg bg-blue-600 px-3 text-sm font-semibold text-white">Lưu điểm</button>
              </div>
            </form>
          </article>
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

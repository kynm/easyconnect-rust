<script setup lang="ts">
import { onMounted, ref } from 'vue'
import { useRoute } from 'vue-router'
import AppShell from '../components/AppShell.vue'
import { apiRequest } from '../services/api'

interface Review {
  quiz_title: string
  final_score: string | null
  show_answers: boolean
  questions: Array<{
    display_order: number
    content: string
    awarded_score: string | null
    options: Array<{ id: string | number; content: string; is_correct?: boolean }>
    student_answer: string | number | Array<string | number> | null
  }>
}

const route = useRoute()
const review = ref<Review | null>(null)
const error = ref('')

onMounted(async () => {
  try {
    review.value = await apiRequest<Review>(`/api/v1/attempts/${encodeURIComponent(String(route.params.publicId))}/review`)
  } catch (e) {
    error.value = e instanceof Error ? e.message : 'Không thể tải kết quả bài kiểm tra.'
  }
})

function chosen(answer: Review['questions'][number]['student_answer'], optionId: string | number) {
  return (Array.isArray(answer) ? answer : [answer]).some((value) =>
    value !== null && String(value) === String(optionId))
}
</script>

<template>
  <AppShell section="student">
    <section class="mx-auto max-w-3xl space-y-4">
      <router-link to="/student/account" class="inline-flex min-h-[44px] items-center font-semibold text-blue-700">← Kết quả học tập</router-link>
      <h1 class="text-2xl font-bold">{{ review?.quiz_title ?? 'Xem lại bài làm' }}</h1>
      <p v-if="error" role="alert" class="rounded-xl bg-red-50 p-4 text-red-700">{{ error }}</p>
      <p v-else-if="!review" role="status">Đang tải kết quả…</p>
      <template v-else>
        <p class="rounded-xl bg-blue-50 p-4 font-semibold text-blue-900">
          {{ review.final_score !== null ? `Điểm số: ${review.final_score}` : 'Điểm chưa được công bố.' }}
        </p>
        <p v-if="!review.show_answers" class="rounded-xl border bg-white p-4 text-slate-700">Đáp án không hiển thị theo cài đặt của bài kiểm tra.</p>
        <article v-for="question in review.show_answers ? review.questions : []" :key="question.display_order" class="space-y-3 rounded-xl border bg-white p-4">
          <h2 class="font-semibold">Câu {{ question.display_order }}
            <span v-if="question.awarded_score !== null" class="text-sm text-slate-600">· {{ question.awarded_score }} điểm</span>
          </h2>
          <p class="whitespace-pre-wrap break-words">{{ question.content }}</p>
          <ul v-if="question.options.length" class="space-y-2">
            <li v-for="option in question.options" :key="option.id" class="flex flex-wrap justify-between gap-2 rounded-lg border p-2 text-sm">
              <span>{{ option.content }}</span>
              <span v-if="option.is_correct || chosen(question.student_answer, option.id)" class="font-semibold text-slate-700">
                {{ [option.is_correct ? 'Đáp án đúng' : '', chosen(question.student_answer, option.id) ? 'Đã chọn' : ''].filter(Boolean).join(' · ') }}
              </span>
            </li>
          </ul>
          <p v-else-if="typeof question.student_answer === 'string'" class="whitespace-pre-wrap break-words text-sm">Câu trả lời: {{ question.student_answer }}</p>
        </article>
      </template>
    </section>
  </AppShell>
</template>

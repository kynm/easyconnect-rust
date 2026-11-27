<script setup lang="ts">
import { onMounted, ref } from 'vue'
import { useRoute } from 'vue-router'
import AppShell from '../components/AppShell.vue'
import { apiRequest } from '../services/api'

interface Review {
  quiz_title: string
  status: string
  show_answers: boolean
  questions: Array<{
    display_order: number
    question_type: string
    content: string
    student_answer: string | null
    max_score: string
    awarded_score: string | null
    teacher_comment: string | null
  }>
}

const id = encodeURIComponent(String(useRoute().params.publicId))
const title = ref('')
const questions = ref<Array<Review['questions'][number] & { score: string; comment: string }>>([])
const error = ref('')
const message = ref('')
const busy = ref(false)
const loading = ref(true)

onMounted(async () => {
  try {
    const review = await apiRequest<Review>(`/api/v1/attempts/${id}/review`)
    title.value = review.quiz_title
    if (review.status === 'IN_PROGRESS' || !review.show_answers) {
      error.value = 'Chưa có quyền chấm lượt làm bài này.'
      return
    }
    questions.value = review.questions.filter(question => ['SHORT_ANSWER', 'ESSAY'].includes(question.question_type))
      .map(question => ({ ...question, score: question.awarded_score ?? '', comment: question.teacher_comment ?? '' }))
  } catch (cause) {
    error.value = cause instanceof Error ? cause.message : 'Không thể tải lượt làm bài.'
  } finally {
    loading.value = false
  }
})

async function save() {
  if (busy.value) return
  const grades = questions.value.filter(question => String(question.score).trim() !== '')
    .map(({ display_order, score, comment }) => ({ display_order, score: String(score), comment }))
  if (!grades.length) {
    error.value = 'Nhập điểm cho ít nhất một câu.'
    return
  }
  busy.value = true
  error.value = ''
  message.value = ''
  try {
    const result = await apiRequest<{ pending: boolean }>(`/api/v1/attempts/${id}/manual-grades`, {
      method: 'POST', body: JSON.stringify({ grades })
    })
    message.value = result.pending ? 'Đã lưu điểm. Lượt thi còn câu chờ chấm.' : 'Đã chấm xong lượt thi.'
  } catch (cause) {
    error.value = cause instanceof Error ? cause.message : 'Không thể lưu điểm.'
  } finally {
    busy.value = false
  }
}
</script>

<template>
  <AppShell section="teacher">
    <div class="mx-auto max-w-3xl space-y-4">
      <h1 class="text-2xl font-bold">Chấm câu trả lời viết</h1>
      <p v-if="title" class="text-sm text-slate-600">{{ title }}</p>
      <p v-if="loading" role="status">Đang tải bài làm…</p>
      <p v-if="error" role="alert" class="rounded-lg bg-red-50 p-3 text-red-800">{{ error }}</p>
      <p v-if="message" role="status" class="rounded-lg bg-emerald-50 p-3 text-emerald-800">{{ message }}</p>
      <p v-if="!loading && !error && !questions.length">Lượt thi không có câu cần chấm thủ công.</p>
      <form v-if="questions.length" class="space-y-4" @submit.prevent="save">
        <article v-for="question in questions" :key="question.display_order" class="space-y-3 rounded-xl border bg-white p-4">
          <h2 class="font-semibold">Câu {{ question.display_order }} · {{ question.max_score }} điểm</h2>
          <p class="whitespace-pre-wrap break-words">{{ question.content }}</p>
          <p class="whitespace-pre-wrap break-words rounded-lg bg-slate-50 p-3">{{ question.student_answer || 'Học sinh chưa trả lời.' }}</p>
          <label class="grid gap-1 text-sm">
            Điểm
            <input v-model="question.score" type="number" min="0" :max="Number(question.max_score)" step="0.01" class="min-h-[44px] w-32 rounded-lg border px-3" />
          </label>
          <label class="grid gap-1 text-sm">
            Nhận xét
            <textarea v-model="question.comment" rows="2" maxlength="5000" class="rounded-lg border p-2" />
          </label>
        </article>
        <button type="submit" :disabled="busy" class="min-h-[44px] rounded-lg bg-blue-700 px-4 text-sm font-semibold text-white">Lưu điểm</button>
      </form>
    </div>
  </AppShell>
</template>

<script setup lang="ts">
import { computed, onBeforeUnmount, onMounted, ref } from 'vue'
import { useRoute } from 'vue-router'
import { apiRequest } from '../services/api'

interface AttemptQuestion {
  display_order: number
  question_type: string
  content: string
  group: { title: string; content: string } | null
  score: string
  options: Array<{ public_id: string; content: string; sort_order: number }>
  student_answer: string | Array<string | null> | null
  flagged_for_review: boolean
}

interface AttemptPayload {
  attempt_public_id: string
  attempt_number: number
  status: string
  remaining_seconds: number
  questions: AttemptQuestion[]
}

const route = useRoute()
const assignmentPublicId = String(route.params.publicId || '')

const attempt = ref<AttemptPayload | null>(null)
const currentIndex = ref(0)
const remainingSeconds = ref(0)
const saveStatus = ref<'idle' | 'saving' | 'saved' | 'error'>('idle')
const submittedResult = ref<{ status: string; final_score: string | null } | null>(null)
const error = ref<string | null>(null)
const submitting = ref(false)
let timerHandle: number | null = null
let saveTimer: number | undefined
let saving: Promise<boolean> | null = null
const pending = new Map<number, { student_answer: AttemptQuestion['student_answer']; flagged_for_review: boolean }>()

const currentQuestion = computed(() => attempt.value?.questions[currentIndex.value] ?? null)

const formattedClock = computed(() => {
  const s = Math.max(0, remainingSeconds.value)
  const mins = Math.floor(s / 60)
  const secs = s % 60
  return `${String(mins).padStart(2, '0')}:${String(secs).padStart(2, '0')}`
})

onMounted(async () => {
  try {
    const data = await apiRequest<AttemptPayload>(
      `/api/v1/attempts/start/${encodeURIComponent(assignmentPublicId)}`,
      { method: 'POST' }
    )
    attempt.value = data
    remainingSeconds.value = data.remaining_seconds
    timerHandle = window.setInterval(() => {
      if (remainingSeconds.value > 0) {
        remainingSeconds.value -= 1
      }
    }, 1000)
  } catch (e: unknown) {
    error.value = e instanceof Error ? e.message : 'Không thể khởi tạo lượt làm bài.'
  }
})

onBeforeUnmount(() => {
  window.clearTimeout(saveTimer)
  if (timerHandle !== null) {
    window.clearInterval(timerHandle)
  }
})

function isOptionSelected(question: AttemptQuestion, optionId: string): boolean {
  if (Array.isArray(question.student_answer)) {
    return question.student_answer.includes(optionId)
  }
  return question.student_answer === optionId
}

function selectOption(question: AttemptQuestion, optionId: string) {
  if (!attempt.value || submittedResult.value || submitting.value) return
  const isMulti =
    question.question_type.toUpperCase() === 'MULTIPLE_CHOICE' ||
    question.question_type.toUpperCase() === 'MULTI_SELECT'
  let nextAnswer: string | string[]
  if (isMulti) {
    const prev = Array.isArray(question.student_answer)
      ? question.student_answer.filter((value): value is string => typeof value === 'string')
      : []
    const idx = prev.indexOf(optionId)
    if (idx >= 0) {
      prev.splice(idx, 1)
    } else {
      prev.push(optionId)
    }
    nextAnswer = prev
  } else {
    nextAnswer = optionId
  }
  queueAnswer(question, nextAnswer)
  void flushAnswers()
}

function acceptsText(question: AttemptQuestion) {
  return ['FILL_BLANK', 'SHORT_ANSWER', 'ESSAY'].includes(question.question_type)
}

function queueAnswer(question: AttemptQuestion, answer: AttemptQuestion['student_answer']) {
  question.student_answer = answer
  pending.set(question.display_order, { student_answer: answer, flagged_for_review: question.flagged_for_review })
  saveStatus.value = 'saving'
  window.clearTimeout(saveTimer)
  saveTimer = window.setTimeout(() => void flushAnswers(), 450)
}

function flushAnswers() {
  window.clearTimeout(saveTimer)
  if (saving) return saving
  const attemptId = attempt.value?.attempt_public_id
  if (!attemptId || !pending.size) return Promise.resolve(true)
  saving = (async () => {
    for (const [position, answer] of pending) {
      pending.delete(position)
      try {
        const res = await apiRequest<{ remaining_seconds: number }>(
          `/api/v1/attempts/${attemptId}/answers`,
          { method: 'POST', body: JSON.stringify({ display_order: position, ...answer }) }
        )
        remainingSeconds.value = res.remaining_seconds
      } catch {
        if (!pending.has(position)) pending.set(position, answer)
        saveStatus.value = 'error'
        return false
      }
    }
    saveStatus.value = 'saved'
    return true
  })().finally(() => { saving = null })
  return saving
}

async function submitExam() {
  if (!attempt.value || submittedResult.value || submitting.value) return
  submitting.value = true
  try {
    if (!(await flushAnswers())) return
    const res = await apiRequest<{ status: string; final_score: string | null }>(
      `/api/v1/attempts/${attempt.value.attempt_public_id}/submit`,
      { method: 'POST' }
    )
    submittedResult.value = res
    if (timerHandle !== null) {
      window.clearInterval(timerHandle)
    }
  } catch (e: unknown) {
    error.value = e instanceof Error ? e.message : 'Không thể nộp bài.'
  } finally {
    submitting.value = false
  }
}
</script>

<template>
  <div class="min-h-screen bg-slate-50 px-4 py-6">
    <div class="mx-auto max-w-4xl">
      <div v-if="error" class="space-y-4 rounded-2xl border border-red-200 bg-red-50 p-5 text-sm text-red-700">
        <p>{{ error }}</p>
        <router-link
          to="/"
          class="inline-flex min-h-[44px] items-center rounded-xl bg-white px-4 text-sm font-semibold text-slate-800 shadow-sm hover:bg-slate-100"
        >
          ← Quay lại trang chính
        </router-link>
      </div>

      <div v-else-if="submittedResult" class="rounded-2xl border border-emerald-200 bg-white p-8 text-center shadow-sm">
        <h1 class="text-2xl font-bold text-slate-900">Đã nộp bài kiểm tra</h1>
        <p class="mt-2 text-sm text-slate-600">Trạng thái: {{ submittedResult.status }}</p>
        <p v-if="submittedResult.final_score !== null" class="mt-4 text-4xl font-extrabold text-blue-600">{{ submittedResult.final_score }} điểm</p>
        <p v-else class="mt-4 rounded-xl bg-amber-50 p-3 text-sm text-amber-900">Điểm sẽ hiển thị khi được công bố.</p>
        <router-link v-if="attempt" :to="`/student/attempts/${attempt.attempt_public_id}/review`"
          class="mt-4 inline-flex min-h-[44px] items-center font-semibold text-blue-700">Xem lại bài làm</router-link>
      </div>

      <template v-else-if="attempt && currentQuestion">
        <header class="mb-4 flex flex-wrap items-center justify-between gap-3 rounded-2xl border border-slate-200 bg-white p-4 shadow-sm">
          <div>
            <span class="text-xs font-semibold uppercase text-slate-500">
              Câu {{ currentQuestion.display_order }} / {{ attempt.questions.length }}
            </span>
            <p class="text-xs text-slate-500">
              Trạng thái lưu:
              <strong v-if="saveStatus === 'saving'" class="text-amber-600">Đang lưu...</strong>
              <strong v-else-if="saveStatus === 'saved'" class="text-emerald-600">Đã lưu lên máy chủ</strong>
              <strong v-else-if="saveStatus === 'error'" class="text-red-600">Lỗi kết nối, hãy thử lại</strong>
              <span v-else>Sẵn sàng</span>
            </p>
          </div>
          <div class="flex items-center gap-3">
            <span class="rounded-xl bg-blue-50 px-3.5 py-2 font-mono text-base font-bold text-blue-700">
              {{ formattedClock }}
            </span>
            <button
              type="button"
              :disabled="submitting"
              class="min-h-[44px] rounded-xl bg-blue-600 px-4 text-sm font-semibold text-white hover:bg-blue-700"
              @click="submitExam"
            >
              Nộp bài
            </button>
          </div>
        </header>

        <section class="rounded-2xl border border-slate-200 bg-white p-6 shadow-sm">
          <div v-if="currentQuestion.group" class="mb-4 rounded-xl bg-slate-50 p-4">
            <h2 class="font-semibold text-slate-900">{{ currentQuestion.group.title }}</h2>
            <p class="mt-2 whitespace-pre-wrap break-words text-sm text-slate-700">{{ currentQuestion.group.content }}</p>
          </div>
          <p class="whitespace-pre-wrap text-base font-medium text-slate-900">
            {{ currentQuestion.content }}
          </p>

          <label v-if="acceptsText(currentQuestion)" class="mt-5 block text-sm font-semibold">
            Câu trả lời
            <textarea :key="currentQuestion.display_order"
              :value="typeof currentQuestion.student_answer === 'string' ? currentQuestion.student_answer : ''"
              :rows="currentQuestion.question_type === 'FILL_BLANK' ? 2 : 6"
              :disabled="submitting" maxlength="20000" class="mt-1 block w-full rounded-xl border p-3 font-normal"
              @input="queueAnswer(currentQuestion, ($event.target as HTMLTextAreaElement).value)" @blur="flushAnswers" />
          </label>
          <div v-else class="mt-5 space-y-3">
            <button
              v-for="opt in currentQuestion.options"
              :key="opt.public_id"
              type="button"
              class="flex min-h-[48px] w-full items-center gap-3 rounded-xl border px-4 py-3 text-left text-sm transition"
              :class="
                isOptionSelected(currentQuestion, opt.public_id)
                  ? 'border-blue-600 bg-blue-50 font-semibold text-blue-900'
                  : 'border-slate-200 hover:border-slate-300'
              "
              @click="selectOption(currentQuestion, opt.public_id)"
            >
              <span>{{ opt.content }}</span>
            </button>
          </div>

          <div class="mt-6 flex items-center justify-between">
            <button
              type="button"
              :disabled="currentIndex === 0"
              class="min-h-[44px] rounded-xl border border-slate-200 px-4 text-sm font-semibold disabled:opacity-40"
              @click="currentIndex -= 1"
            >
              ← Câu trước
            </button>
            <button
              type="button"
              :disabled="currentIndex >= attempt.questions.length - 1"
              class="min-h-[44px] rounded-xl border border-slate-200 px-4 text-sm font-semibold disabled:opacity-40"
              @click="currentIndex += 1"
            >
              Câu tiếp →
            </button>
          </div>
        </section>
      </template>
    </div>
  </div>
</template>

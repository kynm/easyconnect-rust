<script setup lang="ts">
import { onMounted, ref } from 'vue'
import { useRoute } from 'vue-router'
import AppShell from '../components/AppShell.vue'
import { apiRequest, type ClassItem } from '../services/api'

const quizzes = ref<any[]>([])
const questions = ref<any[]>([])
const classes = ref<ClassItem[]>([])
const selectedQ = ref<string[]>([])
const newTitle = ref('')
const assignForm = ref({ quiz_public_id: '', class_public_id: '', duration_minutes: 45, attempt_limit: 1 })
const openAt = ref('')
const closeAt = ref('')
const shuffleQuestions = ref(false)
const shuffleOptions = ref(false)
const scorePolicy = ref('IMMEDIATELY')
const answerPolicy = ref('IMMEDIATELY')
const msg = ref<string | null>(null)
const err = ref<string | null>(null)
const route = useRoute()
const classId = typeof route.query.class === 'string' ? route.query.class : ''

async function loadAll() {
  const [qz, q, c] = await Promise.all([
    apiRequest<any[]>('/api/v1/quizzes').catch(() => []),
    apiRequest<any[]>('/api/v1/questions').catch(() => []),
    apiRequest<ClassItem[]>('/api/v1/classes').catch(() => [])
  ])
  quizzes.value = qz
  questions.value = q
  classes.value = c
}

onMounted(async () => {
  await loadAll()
  if (classes.value.some(row => row.public_id === classId)) assignForm.value.class_public_id = classId
  const quizId = route.query.quiz
  if (typeof quizId === 'string' && quizzes.value.some(row => row.public_id === quizId)) {
    assignForm.value.quiz_public_id = quizId
  }
})

async function createQuiz() {
  err.value = null
  msg.value = null
  try {
    await apiRequest('/api/v1/quizzes', {
      method: 'POST',
      body: JSON.stringify({
        title: newTitle.value,
        default_duration: 45,
        question_public_ids: selectedQ.value
      })
    })
    newTitle.value = ''
    selectedQ.value = []
    msg.value = 'Đã tạo đề thi mới.'
    await loadAll()
  } catch (e: unknown) {
    err.value = e instanceof Error ? e.message : 'Lỗi tạo đề thi.'
  }
}

async function assignToClass() {
  err.value = null
  msg.value = null
  try {
    await apiRequest('/api/v1/quiz-assignments', {
      method: 'POST',
      body: JSON.stringify({
        ...assignForm.value,
        open_at: openAt.value ? new Date(openAt.value).toISOString() : null,
        close_at: closeAt.value ? new Date(closeAt.value).toISOString() : null,
        shuffle_questions: shuffleQuestions.value,
        shuffle_options: shuffleOptions.value,
        show_score_policy: scorePolicy.value,
        show_answer_policy: answerPolicy.value
      })
    })
    msg.value = 'Đã giao đề kiểm tra vào lớp!'
  } catch (e: unknown) {
    err.value = e instanceof Error ? e.message : 'Không thể giao đề.'
  }
}
</script>

<template>
  <AppShell section="teacher">
    <div class="space-y-6">
      <div class="flex flex-wrap items-center justify-between gap-3">
        <h1 class="text-2xl font-extrabold text-slate-900">Đề kiểm tra &amp; Giao đề</h1>
        <router-link :to="{ path: '/teacher/exam-import', query: classId ? { class: classId } : {} }" class="inline-flex min-h-[44px] items-center rounded-xl border border-blue-600 px-4 text-sm font-semibold text-blue-600">
          + Nhập đề thông minh
        </router-link>
      </div>
      <RouterLink v-if="assignForm.class_public_id === classId && classId" :to="{ path: `/teacher/classes/${encodeURIComponent(classId)}`, query: { tab: 'quizzes' } }" class="inline-flex min-h-[44px] items-center text-sm font-semibold text-blue-700">Về bài kiểm tra của lớp</RouterLink>

      <div v-if="msg" class="rounded-xl border border-emerald-200 bg-emerald-50 p-3 text-sm text-emerald-800">{{ msg }}</div>
      <div v-if="err" class="rounded-xl border border-red-200 bg-red-50 p-3 text-sm text-red-700">{{ err }}</div>

      <div class="grid grid-cols-1 gap-6 lg:grid-cols-2">
        <form class="space-y-3 rounded-2xl border border-slate-200 bg-white p-5" @submit.prevent="createQuiz">
          <h2 class="text-base font-bold text-slate-900">Tạo đề từ ngân hàng câu hỏi</h2>
          <input v-model="newTitle" type="text" required placeholder="Tên đề kiểm tra..." class="min-h-[44px] w-full rounded-xl border border-slate-300 px-3 text-sm" />
          <div class="max-h-40 space-y-1.5 overflow-y-auto rounded-xl border border-slate-200 p-3 text-xs">
            <label v-for="q in questions" :key="q.public_id" class="flex items-center gap-2">
              <input v-model="selectedQ" :value="q.public_id" type="checkbox" />
              <span class="truncate">{{ q.content }}</span>
            </label>
          </div>
          <button type="submit" class="min-h-[44px] rounded-xl bg-blue-600 px-4 text-sm font-semibold text-white">Tạo đề thi</button>
        </form>

        <form class="space-y-3 rounded-2xl border border-slate-200 bg-white p-5" @submit.prevent="assignToClass">
          <h2 class="text-base font-bold text-slate-900">Giao đề vào lớp học</h2>
          <select v-model="assignForm.quiz_public_id" required class="min-h-[44px] w-full rounded-xl border border-slate-300 px-3 text-sm">
            <option value="">Chọn đề kiểm tra...</option>
            <option v-for="q in quizzes" :key="q.public_id" :value="q.public_id">{{ q.title }}</option>
          </select>
          <select v-model="assignForm.class_public_id" required class="min-h-[44px] w-full rounded-xl border border-slate-300 px-3 text-sm">
            <option value="">Chọn lớp học...</option>
            <option v-for="c in classes" :key="c.public_id" :value="c.public_id">{{ c.name }}</option>
          </select>
          <div class="grid grid-cols-2 gap-3">
            <input v-model.number="assignForm.duration_minutes" type="number" min="1" class="min-h-[44px] rounded-xl border border-slate-300 px-3 text-sm" placeholder="Phút" />
            <input v-model.number="assignForm.attempt_limit" type="number" min="1" class="min-h-[44px] rounded-xl border border-slate-300 px-3 text-sm" placeholder="Số lượt" />
          </div>
          <div class="grid gap-3 sm:grid-cols-2">
            <label class="min-w-0 text-sm font-semibold text-slate-700">
              Giờ mở
              <input v-model="openAt" type="datetime-local" class="mt-1 block min-h-[44px] w-full rounded-xl border border-slate-300 px-2 text-sm" />
            </label>
            <label class="min-w-0 text-sm font-semibold text-slate-700">
              Giờ đóng
              <input v-model="closeAt" type="datetime-local" class="mt-1 block min-h-[44px] w-full rounded-xl border border-slate-300 px-2 text-sm" />
            </label>
          </div>
          <p class="text-xs text-slate-500">Giờ theo thiết bị của bạn. Có thể để trống nếu không đặt lịch.</p>
          <label class="flex min-h-[44px] items-center gap-2 text-sm">
            <input v-model="shuffleQuestions" type="checkbox" />
            Trộn thứ tự câu hỏi
          </label>
          <label class="flex min-h-[44px] items-center gap-2 text-sm">
            <input v-model="shuffleOptions" type="checkbox" />
            Trộn thứ tự lựa chọn
          </label>
          <div class="grid gap-3 sm:grid-cols-2">
            <label class="min-w-0 text-sm font-semibold text-slate-700">
              Công bố điểm
              <select v-model="scorePolicy" class="mt-1 block min-h-[44px] w-full rounded-xl border border-slate-300 px-2 text-sm">
                <option value="IMMEDIATELY">Sau khi nộp</option>
                <option value="AFTER_CLOSE">Khi bài kiểm tra đóng</option>
                <option value="TEACHER_PUBLISH">Khi giáo viên công bố</option>
              </select>
            </label>
            <label class="min-w-0 text-sm font-semibold text-slate-700">
              Hiển thị đáp án
              <select v-model="answerPolicy" class="mt-1 block min-h-[44px] w-full rounded-xl border border-slate-300 px-2 text-sm">
                <option value="IMMEDIATELY">Sau khi nộp</option>
                <option value="AFTER_CLOSE">Khi bài kiểm tra đóng</option>
                <option value="NEVER">Ẩn đáp án</option>
              </select>
            </label>
          </div>
          <button type="submit" class="min-h-[44px] rounded-xl bg-slate-900 px-4 text-sm font-semibold text-white">Giao đề ngay</button>
        </form>
      </div>

      <div class="grid grid-cols-1 gap-4 md:grid-cols-2">
        <article v-for="q in quizzes" :key="q.public_id" class="flex items-center justify-between rounded-2xl border border-slate-200 bg-white p-5 shadow-sm">
          <div>
            <h3 class="font-bold text-slate-900">{{ q.title }}</h3>
            <p class="mt-1 text-xs text-slate-500">{{ q.default_duration }} phút · Tổng điểm {{ q.total_score }} · {{ q.status }}</p>
          </div>
          <router-link :to="`/teacher/quizzes/${q.public_id}/analytics`" class="rounded-xl bg-blue-50 px-3 py-2 text-xs font-semibold text-blue-700 hover:bg-blue-100">
            Phổ điểm
          </router-link>
        </article>
      </div>
    </div>
  </AppShell>
</template>

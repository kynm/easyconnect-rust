<script setup lang="ts">
import { onMounted, ref } from 'vue'
import AppShell from '../components/AppShell.vue'
import { apiRequest } from '../services/api'

const banks = ref<any[]>([])
const questions = ref<any[]>([])
const newBank = ref({ name: '', subject: '' })
const qForm = ref({
  content: '',
  question_type: 'SINGLE_CHOICE',
  default_score: '1.00',
  optA: '',
  optB: '',
  optC: '',
  optD: '',
  correct: 'A'
})

async function loadAll() {
  const [b, q] = await Promise.all([
    apiRequest<any[]>('/api/v1/question-banks').catch(() => []),
    apiRequest<any[]>('/api/v1/questions').catch(() => [])
  ])
  banks.value = b
  questions.value = q
}

onMounted(loadAll)

async function createBank() {
  await apiRequest('/api/v1/question-banks', { method: 'POST', body: JSON.stringify(newBank.value) })
  newBank.value = { name: '', subject: '' }
  await loadAll()
}

async function createQuestion() {
  const opts = [
    { label: 'A', content: qForm.value.optA },
    { label: 'B', content: qForm.value.optB },
    { label: 'C', content: qForm.value.optC },
    { label: 'D', content: qForm.value.optD }
  ]
    .filter((o) => o.content.trim())
    .map((o) => ({ content: o.content.trim(), is_correct: o.label === qForm.value.correct }))

  await apiRequest('/api/v1/questions', {
    method: 'POST',
    body: JSON.stringify({
      question_type: qForm.value.question_type,
      content: qForm.value.content,
      default_score: qForm.value.default_score,
      options: opts
    })
  })
  qForm.value.content = ''
  qForm.value.optA = ''
  qForm.value.optB = ''
  qForm.value.optC = ''
  qForm.value.optD = ''
  await loadAll()
}
</script>

<template>
  <AppShell section="teacher">
    <div class="space-y-6">
      <div class="flex flex-wrap items-center justify-between gap-3">
        <h1 class="text-2xl font-extrabold text-slate-900">Ngân hàng câu hỏi</h1>
        <router-link to="/teacher/exam-import" class="inline-flex min-h-[44px] items-center rounded-xl border border-blue-600 px-4 text-sm font-semibold text-blue-600">
          Nhập đề từ Word/Excel →
        </router-link>
      </div>

      <form class="flex flex-wrap gap-3 rounded-2xl border border-slate-200 bg-white p-5" @submit.prevent="createBank">
        <input v-model="newBank.name" type="text" required placeholder="Tên bộ câu hỏi mới..." class="min-h-[44px] flex-1 rounded-xl border border-slate-300 px-3 text-sm" />
        <input v-model="newBank.subject" type="text" placeholder="Môn học" class="min-h-[44px] rounded-xl border border-slate-300 px-3 text-sm" />
        <button type="submit" class="min-h-[44px] rounded-xl bg-slate-900 px-4 text-sm font-semibold text-white">Tạo bộ đề</button>
      </form>

      <form class="space-y-3 rounded-2xl border border-slate-200 bg-white p-5" @submit.prevent="createQuestion">
        <h2 class="text-base font-bold text-slate-900">Thêm câu hỏi nhanh</h2>
        <textarea v-model="qForm.content" rows="2" required placeholder="Nội dung câu hỏi..." class="w-full rounded-xl border border-slate-300 p-3 text-sm" />
        <div class="grid grid-cols-1 gap-3 sm:grid-cols-2">
          <input v-model="qForm.optA" type="text" placeholder="Đáp án A" class="min-h-[44px] rounded-xl border border-slate-300 px-3 text-sm" />
          <input v-model="qForm.optB" type="text" placeholder="Đáp án B" class="min-h-[44px] rounded-xl border border-slate-300 px-3 text-sm" />
          <input v-model="qForm.optC" type="text" placeholder="Đáp án C" class="min-h-[44px] rounded-xl border border-slate-300 px-3 text-sm" />
          <input v-model="qForm.optD" type="text" placeholder="Đáp án D" class="min-h-[44px] rounded-xl border border-slate-300 px-3 text-sm" />
        </div>
        <div class="flex flex-wrap items-center justify-between gap-3">
          <select v-model="qForm.correct" class="min-h-[44px] rounded-xl border border-slate-300 px-3 text-sm">
            <option value="A">Đáp án đúng: A</option>
            <option value="B">Đáp án đúng: B</option>
            <option value="C">Đáp án đúng: C</option>
            <option value="D">Đáp án đúng: D</option>
          </select>
          <button type="submit" class="min-h-[44px] rounded-xl bg-blue-600 px-5 text-sm font-semibold text-white">+ Lưu câu hỏi</button>
        </div>
      </form>

      <div class="space-y-3">
        <p class="text-sm font-bold text-slate-700">Tổng số câu hỏi ({{ questions.length }}) · Bộ câu hỏi ({{ banks.length }})</p>
        <div v-for="q in questions" :key="q.public_id" class="rounded-2xl border border-slate-200 bg-white p-4">
          <p class="text-xs font-semibold text-blue-600">{{ q.question_type }} · {{ q.default_score }} điểm</p>
          <p class="mt-1 text-sm text-slate-900">{{ q.content }}</p>
        </div>
      </div>
    </div>
  </AppShell>
</template>

<script setup lang="ts">
import { computed, onMounted, ref } from 'vue'
import AppShell from '../components/AppShell.vue'
import { apiRequest } from '../services/api'

const banks = ref<any[]>([])
const questions = ref<any[]>([])
const newBank = ref({ name: '', subject: '' })
interface QuestionGroup { public_id: string; title: string; group_type: string; content: string }
const groups = ref<QuestionGroup[]>([])
const groupForm = ref({ title: '', group_type: 'PASSAGE', content: '' })
const showGroupForm = ref(false)
const groupError = ref('')
const qForm = ref({
  content: '',
  question_type: 'SINGLE_CHOICE',
  default_score: '1.00',
  bank_public_id: '',
  group_public_id: '',
  blank_number: '',
  optA: '',
  optB: '',
  optC: '',
  optD: '',
  correct: 'A'
})
const writtenQuestion = computed(() => ['SHORT_ANSWER', 'ESSAY'].includes(qForm.value.question_type))
const fillBlank = computed(() => qForm.value.question_type === 'FILL_BLANK')
const blankNumbers = computed(() => {
  const group = groups.value.find(item => item.public_id === qForm.value.group_public_id)
  return group?.group_type === 'CLOZE'
    ? [...group.content.matchAll(/\[\[(\d+)\]\]/g)].map(match => Number(match[1]))
    : []
})
const questionError = ref('')

async function loadAll() {
  const [b, q, g] = await Promise.all([
    apiRequest<any[]>('/api/v1/question-banks').catch(() => []),
    apiRequest<any[]>('/api/v1/questions').catch(() => []),
    apiRequest<QuestionGroup[]>('/api/v1/question-groups').catch(() => []),
  ])
  banks.value = b
  questions.value = q
  groups.value = g
}

onMounted(loadAll)

async function createBank() {
  await apiRequest('/api/v1/question-banks', { method: 'POST', body: JSON.stringify(newBank.value) })
  newBank.value = { name: '', subject: '' }
  await loadAll()
}

async function createQuestion() {
  questionError.value = ''
  const opts = [
    { label: 'A', content: qForm.value.optA },
    { label: 'B', content: qForm.value.optB },
    { label: 'C', content: qForm.value.optC },
    { label: 'D', content: qForm.value.optD }
  ]
    .filter((o) => o.content.trim())
    .map((o) => ({ content: o.content.trim(), is_correct: fillBlank.value || o.label === qForm.value.correct }))

  try {
    await apiRequest('/api/v1/questions', {
      method: 'POST',
      body: JSON.stringify({
        question_type: qForm.value.question_type,
        content: qForm.value.content,
        default_score: qForm.value.default_score,
        bank_public_id: qForm.value.bank_public_id || null,
        group_public_id: qForm.value.group_public_id || null,
        blank_number: blankNumbers.value.length && qForm.value.blank_number !== '' ? Number(qForm.value.blank_number) : null,
        options: writtenQuestion.value ? [] : opts
      })
    })
    qForm.value.content = ''
    qForm.value.optA = ''
    qForm.value.optB = ''
    qForm.value.optC = ''
    qForm.value.optD = ''
    qForm.value.blank_number = ''
    await loadAll()
  } catch (error) {
    questionError.value = error instanceof Error ? error.message : 'Không thể lưu câu hỏi.'
  }
}

async function createGroup() {
  groupError.value = ''
  try {
    const group = await apiRequest<QuestionGroup>('/api/v1/question-groups', {
      method: 'POST',
      body: JSON.stringify(groupForm.value),
    })
    groups.value.unshift(group)
    qForm.value.group_public_id = group.public_id
    qForm.value.blank_number = ''
    groupForm.value = { title: '', group_type: 'PASSAGE', content: '' }
    showGroupForm.value = false
  } catch (error) {
    groupError.value = error instanceof Error ? error.message : 'Không thể tạo nhóm câu hỏi.'
  }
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

      <section class="space-y-3 rounded-2xl border bg-white p-4">
        <button type="button" :aria-expanded="showGroupForm" class="min-h-[44px] rounded-lg border px-3 text-sm font-semibold"
          @click="showGroupForm = !showGroupForm">Tạo nhóm đọc hiểu hoặc điền khuyết</button>
        <form v-if="showGroupForm" class="space-y-3" @submit.prevent="createGroup">
          <p v-if="groupError" role="alert" class="text-sm text-red-700">{{ groupError }}</p>
          <label class="block text-sm">Tên nhóm <input v-model="groupForm.title" class="block min-h-[44px] w-full rounded-lg border px-3" required minlength="2" maxlength="200" /></label>
          <label class="block text-sm">Loại nhóm <select v-model="groupForm.group_type" class="block min-h-[44px] w-full rounded-lg border px-3">
            <option value="PASSAGE">Đọc hiểu</option><option value="CLOZE">Điền khuyết theo đoạn</option>
          </select></label>
          <label class="block text-sm">Đoạn văn <textarea v-model="groupForm.content" class="block min-h-[44px] w-full rounded-lg border p-3" required maxlength="50000" /></label>
          <p v-if="groupForm.group_type === 'CLOZE'" class="text-sm text-slate-600">Đánh dấu mỗi chỗ trống bằng một số riêng, ví dụ [[1]] và [[2]].</p>
          <button class="min-h-[44px] rounded-lg bg-blue-700 px-4 text-sm font-semibold text-white">Lưu nhóm</button>
        </form>
      </section>
      <form class="space-y-3 rounded-2xl border border-slate-200 bg-white p-5" @submit.prevent="createQuestion">
        <h2 class="text-base font-bold text-slate-900">Thêm câu hỏi nhanh</h2>
        <p v-if="questionError" role="alert" class="rounded-lg bg-red-50 p-2 text-sm text-red-800">{{ questionError }}</p>
        <div class="grid gap-3 sm:grid-cols-2">
          <label class="grid gap-1 text-sm font-semibold">Bộ câu hỏi
            <select v-model="qForm.bank_public_id" class="min-h-[44px] rounded-lg border px-3">
              <option value="">Không chọn bộ câu hỏi</option>
              <option v-for="bank in banks" :key="bank.public_id" :value="bank.public_id">{{ bank.name }}</option>
            </select>
          </label>
          <label class="grid gap-1 text-sm font-semibold">Nhóm đọc hiểu hoặc điền khuyết
            <select v-model="qForm.group_public_id" class="min-h-[44px] rounded-lg border px-3" @change="qForm.blank_number = ''">
              <option value="">Câu độc lập</option>
              <option v-for="group in groups" :key="group.public_id" :value="group.public_id">{{ group.title }}</option>
            </select>
          </label>
          <label v-if="blankNumbers.length" class="grid gap-1 text-sm font-semibold">Chỗ trống
            <select v-model="qForm.blank_number" required class="min-h-[44px] rounded-lg border px-3">
              <option value="">Chọn số chỗ trống</option>
              <option v-for="number in blankNumbers" :key="number" :value="String(number)">{{ number }}</option>
            </select>
          </label>
        </div>
        <label class="grid gap-1 text-sm font-semibold">Dạng câu hỏi
          <select v-model="qForm.question_type" class="min-h-[44px] rounded-xl border border-slate-300 px-3">
            <option value="SINGLE_CHOICE">Trắc nghiệm một đáp án</option>
            <option value="FILL_BLANK">Điền khuyết tự chấm</option>
            <option value="SHORT_ANSWER">Trả lời ngắn do giáo viên chấm</option>
            <option value="ESSAY">Tự luận do giáo viên chấm</option>
          </select>
        </label>
        <textarea v-model="qForm.content" rows="2" required placeholder="Nội dung câu hỏi..." class="w-full rounded-xl border border-slate-300 p-3 text-sm" />
        <p v-if="fillBlank" class="text-sm text-slate-600">Nhập các đáp án được chấp nhận.</p>
        <div v-if="!writtenQuestion" class="grid grid-cols-1 gap-3 sm:grid-cols-2">
          <input v-model="qForm.optA" type="text" placeholder="Đáp án A" class="min-h-[44px] rounded-xl border border-slate-300 px-3 text-sm" />
          <input v-model="qForm.optB" type="text" placeholder="Đáp án B" class="min-h-[44px] rounded-xl border border-slate-300 px-3 text-sm" />
          <input v-model="qForm.optC" type="text" placeholder="Đáp án C" class="min-h-[44px] rounded-xl border border-slate-300 px-3 text-sm" />
          <input v-model="qForm.optD" type="text" placeholder="Đáp án D" class="min-h-[44px] rounded-xl border border-slate-300 px-3 text-sm" />
        </div>
        <div class="flex flex-wrap items-center justify-between gap-3">
          <select v-if="!writtenQuestion && !fillBlank" v-model="qForm.correct" class="min-h-[44px] rounded-xl border border-slate-300 px-3 text-sm">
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

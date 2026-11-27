<script setup lang="ts">
import { computed, onMounted, ref } from 'vue'
import { RouterLink, useRoute } from 'vue-router'
import AppShell from '../components/AppShell.vue'
import { apiRequest, apiUpload } from '../services/api'

const questionTypes = {
  SINGLE_CHOICE: 'Một đáp án',
  MULTIPLE_CHOICE: 'Nhiều đáp án',
  TRUE_FALSE: 'Đúng / sai',
  FILL_BLANK: 'Điền đáp án',
  SHORT_ANSWER: 'Trả lời ngắn',
  ESSAY: 'Tự luận',
}
const route = useRoute()

interface Question {
  content: string
  question_type: keyof typeof questionTypes
  score: string | number
  options: { content: string; is_correct: boolean }[]
  answer_verified: boolean
}

interface ExamContent {
  quiz_title: string
  questions: Question[]
  warnings?: string[]
}

interface ImportResult {
  quiz_public_id: string
  questions_imported: number
  total_score: string
}

interface ImportSummary {
  public_id: string
  source_name: string
  status: string
  revision: number
}

interface ExamDraft extends ImportSummary {
  draft: ExamContent
  result?: ImportResult
}

const imports = ref<ImportSummary[]>([])
const activeDraft = ref<ExamDraft | null>(null)
const busy = ref(false)
const changed = ref(false)
const err = ref('')
const msg = ref('')
const editable = computed(() => activeDraft.value?.status === 'DRAFT')
const basePath = '/api/v1/exam-imports'
const field = 'w-full min-h-[44px] rounded-lg border border-slate-300 px-3 py-2 text-sm'
const button = 'min-h-[44px] rounded-lg border border-slate-300 px-3 text-sm font-semibold disabled:opacity-50'

function draftPath(id: string) {
  return `${basePath}/${encodeURIComponent(id)}`
}

function selectDraft(draft: ExamDraft | null) {
  activeDraft.value = draft
  changed.value = false
}

async function run(action: () => Promise<void>) {
  if (busy.value) return
  busy.value = true
  err.value = ''
  msg.value = ''
  try {
    await action()
  } catch (error: unknown) {
    err.value = error instanceof Error ? error.message : 'Không thể xử lý bản nhập đề.'
  } finally {
    busy.value = false
  }
}

async function loadImports() {
  imports.value = await apiRequest<ImportSummary[]>(basePath)
}

onMounted(() => run(loadImports))

function mayLeave() {
  return !changed.value || window.confirm('Bỏ các chỉnh sửa chưa lưu?')
}

function uploadExamFile(event: Event) {
  const input = event.target as HTMLInputElement
  const file = input.files?.[0]
  input.value = ''
  if (!file || !mayLeave()) return
  return run(async () => {
    if (file.name.toLowerCase().endsWith('.json')) {
      const parsed = JSON.parse(await file.text()) as ExamContent
      const created = await apiRequest<ImportSummary>(basePath, {
        method: 'POST',
        body: JSON.stringify({ ...parsed, source_name: file.name }),
      })
      selectDraft(await apiRequest<ExamDraft>(draftPath(created.public_id)))
    } else {
      const form = new FormData()
      form.append('file', file)
      selectDraft(await apiUpload<ExamDraft>(`${basePath}/upload`, form))
    }
    msg.value = 'Đã tạo bản nháp. Kiểm tra từng câu trước khi tạo đề thi.'
    await loadImports()
  })
}

function openImport(id: string) {
  if (!mayLeave()) return
  return run(async () => selectDraft(await apiRequest<ExamDraft>(draftPath(id))))
}

function exportJson() {
  if (!activeDraft.value) return
  const { quiz_title, questions } = activeDraft.value.draft
  const blob = new Blob([JSON.stringify({ quiz_title, questions }, null, 2)], { type: 'application/json' })
  const href = URL.createObjectURL(blob)
  const link = document.createElement('a')
  link.href = href
  link.download = `de-thi-${activeDraft.value.public_id}.json`
  link.click()
  window.setTimeout(() => URL.revokeObjectURL(href), 1000)
}

function save() {
  const draft = activeDraft.value
  if (!draft || !editable.value) return
  return run(async () => {
    const saved = await apiRequest<ImportSummary>(draftPath(draft.public_id), {
      method: 'PUT',
      body: JSON.stringify({ ...draft.draft, revision: draft.revision }),
    })
    draft.revision = saved.revision
    changed.value = false
    msg.value = 'Đã lưu bản nháp.'
    await loadImports()
  })
}

function commit() {
  const draft = activeDraft.value
  if (!draft || !editable.value || changed.value) return
  return run(async () => {
    const result = await apiRequest<ImportResult>(`${draftPath(draft.public_id)}/commit?revision=${draft.revision}`, { method: 'POST' })
    draft.status = 'COMMITTED'
    draft.result = result
    msg.value = `Đã tạo đề thi gồm ${result.questions_imported} câu, tổng ${result.total_score} điểm.`
    await loadImports()
  })
}

function deleteDraft() {
  const draft = activeDraft.value
  if (!draft || !window.confirm('Xóa bản nháp nhập đề này?')) return
  return run(async () => {
    await apiRequest(`${draftPath(draft.public_id)}?revision=${draft.revision}`, { method: 'DELETE' })
    selectDraft(null)
    msg.value = 'Đã xóa bản nháp.'
    await loadImports()
  })
}

function touch(question: Question) {
  question.answer_verified = false
  changed.value = true
}

function manual(question: Question) {
  return question.question_type === 'SHORT_ANSWER' || question.question_type === 'ESSAY'
}

function changeType(question: Question) {
  question.options = question.question_type === 'TRUE_FALSE'
    ? [{ content: 'Đúng', is_correct: false }, { content: 'Sai', is_correct: false }]
    : []
  touch(question)
}

function addOption(question: Question) {
  question.options.push({ content: '', is_correct: question.question_type === 'FILL_BLANK' })
  touch(question)
}

function addQuestion(questions: Question[]) {
  questions.push({ content: '', question_type: 'SHORT_ANSWER', score: 1, options: [], answer_verified: false })
  changed.value = true
}

function moveQuestion(questions: Question[], index: number, offset: number) {
  const [question] = questions.splice(index, 1)
  questions.splice(index + offset, 0, question)
  changed.value = true
}
</script>

<template>
  <AppShell section="teacher">
    <div class="space-y-5">
      <h1 class="text-2xl font-extrabold text-slate-900">Nhập đề thi</h1>
      <p v-if="msg" role="status" class="rounded-lg bg-emerald-50 p-3 text-sm text-emerald-800">{{ msg }}</p>
      <p v-if="err" role="alert" class="rounded-lg bg-red-50 p-3 text-sm text-red-800">{{ err }}</p>

      <label class="block rounded-xl border border-dashed bg-white p-4 text-sm font-semibold">
        Chọn tệp đề thi (.docx, .xlsx, .txt, .json)
        <input class="mt-2 block min-h-[44px] w-full" type="file" accept=".docx,.xlsx,.txt,.json" :disabled="busy" @change="uploadExamFile" />
      </label>

      <section v-if="activeDraft" class="space-y-4 rounded-xl border bg-white p-4">
        <div class="flex flex-wrap items-center justify-between gap-2">
          <h2 class="break-all font-bold">{{ activeDraft.source_name }}</h2>
          <button type="button" :class="button" :disabled="busy" @click="exportJson">Tải JSON</button>
        </div>
        <RouterLink v-if="activeDraft.result?.quiz_public_id"
          :to="{ path: '/teacher/quizzes', query: { class: route.query.class, quiz: activeDraft.result.quiz_public_id } }"
          class="text-sm font-semibold text-blue-700 underline">Mở danh sách đề thi</RouterLink>
        <ul v-if="activeDraft.draft.warnings?.length" class="list-disc rounded-lg bg-amber-50 py-2 pl-8 pr-3 text-sm text-amber-900">
          <li v-for="(warning, index) in activeDraft.draft.warnings" :key="index">{{ warning }}</li>
        </ul>
        <form class="space-y-4" @submit.prevent="save">
          <fieldset :disabled="busy || !editable" class="space-y-4">
            <label class="block text-sm font-semibold">Tiêu đề đề thi
              <input v-model="activeDraft.draft.quiz_title" :class="field" maxlength="200" required @input="changed = true" />
            </label>
            <fieldset v-for="(q, index) in activeDraft.draft.questions" :key="index" class="space-y-3 rounded-lg border p-3">
              <legend class="px-1 text-sm font-semibold">Câu {{ index + 1 }}</legend>
              <div class="flex flex-wrap gap-2" v-if="editable">
                <button type="button" :class="button" :disabled="index === 0" @click="moveQuestion(activeDraft.draft.questions, index, -1)">Lên</button>
                <button type="button" :class="button" :disabled="index === activeDraft.draft.questions.length - 1" @click="moveQuestion(activeDraft.draft.questions, index, 1)">Xuống</button>
                <button type="button" :class="button" :disabled="activeDraft.draft.questions.length === 1" @click="activeDraft.draft.questions.splice(index, 1); changed = true">Xóa câu</button>
              </div>
              <label class="block text-sm">Nội dung
                <textarea v-model="q.content" :class="field" required maxlength="20000" rows="2" @input="touch(q)" />
              </label>
              <div class="grid gap-3 sm:grid-cols-2">
                <label class="text-sm">Loại câu hỏi
                  <select v-model="q.question_type" :class="field" @change="changeType(q)">
                    <option v-for="(name, kind) in questionTypes" :key="kind" :value="kind">{{ name }}</option>
                  </select>
                </label>
                <label class="text-sm">Điểm
                  <input v-model="q.score" :class="field" type="number" min="0.01" max="100" step="0.01" required @input="touch(q)" />
                </label>
              </div>
              <div v-if="!manual(q)" class="space-y-2">
                <div v-for="(option, optionIndex) in q.options" :key="optionIndex" class="grid items-center gap-2 sm:grid-cols-[minmax(0,1fr)_auto_auto]">
                  <input v-model="option.content" :class="field" :aria-label="`Nội dung đáp án ${optionIndex + 1}`" maxlength="10000" required @input="touch(q)" />
                  <label v-if="q.question_type !== 'FILL_BLANK'" class="flex min-h-[44px] items-center gap-2 text-sm">
                    <input v-model="option.is_correct" type="checkbox" @change="touch(q)" /> Đáp án đúng
                  </label>
                  <button v-if="editable && q.question_type !== 'TRUE_FALSE'" type="button" :class="button" @click="q.options.splice(optionIndex, 1); touch(q)">Xóa đáp án {{ optionIndex + 1 }}</button>
                </div>
                <button v-if="editable && q.question_type !== 'TRUE_FALSE'" type="button" :class="button" :disabled="q.options.length >= 20" @click="addOption(q)">Thêm đáp án</button>
              </div>
              <label class="flex min-h-[44px] items-center gap-2 text-sm font-semibold">
                <input v-model="q.answer_verified" type="checkbox" @change="changed = true" />
                {{ manual(q) ? 'Đã kiểm tra nội dung câu chấm tay' : 'Đã xác nhận đáp án' }}
              </label>
            </fieldset>
            <button v-if="editable" type="button" :class="button" :disabled="activeDraft.draft.questions.length >= 500" @click="addQuestion(activeDraft.draft.questions)">Thêm câu</button>
          </fieldset>
          <div v-if="editable" class="flex flex-wrap gap-2">
            <button type="submit" :class="button" :disabled="busy || !changed">Lưu bản nháp</button>
            <button type="button" :class="button" :disabled="busy || changed || activeDraft.draft.questions.some(q => !q.answer_verified)" @click="commit">Tạo đề thi</button>
            <button type="button" :class="button" :disabled="busy" @click="deleteDraft">Xóa bản nháp</button>
          </div>
        </form>
      </section>
      <section class="space-y-2 rounded-xl border bg-white p-4">
        <h2 class="font-bold">Lịch sử nhập đề</h2>
        <p v-if="!imports.length" class="text-sm text-slate-600">Chưa có bản nhập đề.</p>
        <div v-for="item in imports" :key="item.public_id" class="flex flex-wrap items-center justify-between gap-2 border-t pt-2 text-sm">
          <span class="break-all">{{ item.source_name }} · {{ item.status === 'DRAFT' ? 'Bản nháp' : 'Đã tạo đề' }}</span>
          <button type="button" :class="button" :disabled="busy" @click="openImport(item.public_id)">Mở</button>
        </div>
      </section>
    </div>
  </AppShell>
</template>

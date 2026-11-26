<script setup lang="ts">
import { onMounted, ref } from 'vue'
import AppShell from '../components/AppShell.vue'
import { apiRequest, apiUpload } from '../services/api'

const imports = ref<any[]>([])
const activeDraft = ref<any | null>(null)
const err = ref<string | null>(null)
const msg = ref<string | null>(null)

async function loadImports() {
  imports.value = await apiRequest<any[]>('/api/v1/exam-imports').catch(() => [])
}

onMounted(loadImports)

async function uploadExamFile(e: Event) {
  const f = (e.target as HTMLInputElement).files?.[0]
  if (!f) return
  err.value = null
  msg.value = null
  try {
    const fd = new FormData()
    fd.append('file', f)
    activeDraft.value = await apiUpload<any>('/api/v1/exam-imports/upload', fd)
    msg.value = 'Đã phân tích tệp thành công! Vui lòng xác nhận đáp án đúng trước khi Commit.'
    await loadImports()
  } catch (error: unknown) {
    err.value = error instanceof Error ? error.message : 'Lỗi đọc tệp đề.'
  }
}

async function openImport(pub: string) {
  activeDraft.value = await apiRequest<any>(`/api/v1/exam-imports/${encodeURIComponent(pub)}`)
}

async function saveAndCommit() {
  if (!activeDraft.value) return
  err.value = null
  msg.value = null
  try {
    await apiRequest(`/api/v1/exam-imports/${encodeURIComponent(activeDraft.value.public_id)}`, {
      method: 'PUT',
      body: JSON.stringify({
        quiz_title: activeDraft.value.draft.quiz_title,
        questions: activeDraft.value.draft.questions
      })
    })
    const res = await apiRequest<any>(
      `/api/v1/exam-imports/${encodeURIComponent(activeDraft.value.public_id)}/commit`,
      { method: 'POST', body: '{}' }
    )
    msg.value = `Đã tạo đề thi thành công (${res.questions_imported} câu, tổng ${res.total_score} điểm).`
    await loadImports()
  } catch (error: unknown) {
    err.value = error instanceof Error ? error.message : 'Lỗi commit bản nhập đề.'
  }
}
</script>

<template>
  <AppShell section="teacher">
    <div class="space-y-6">
      <div>
        <h1 class="text-2xl font-extrabold text-slate-900">Nhập đề thông minh (.docx / .xlsx / .txt)</h1>
        <p class="text-sm text-slate-600">Tách câu hỏi tự động ở Rust server và yêu cầu giáo viên xác nhận đáp án (EC-QUIZ-IMPORT-001).</p>
      </div>

      <div v-if="msg" class="rounded-xl border border-emerald-200 bg-emerald-50 p-3 text-sm text-emerald-800">{{ msg }}</div>
      <div v-if="err" class="rounded-xl border border-red-200 bg-red-50 p-3 text-sm text-red-700">{{ err }}</div>

      <div class="rounded-2xl border border-dashed border-blue-300 bg-white p-6">
        <label class="block text-sm font-bold text-slate-900" for="imp-file">Chọn tệp đề thi (.docx, .xlsx, .txt)</label>
        <input id="imp-file" type="file" accept=".docx,.xlsx,.txt" class="mt-2 text-xs" @change="uploadExamFile" />
      </div>

      <div v-if="activeDraft && activeDraft.draft" class="space-y-4 rounded-2xl border border-slate-200 bg-white p-6 shadow-sm">
        <div class="flex flex-wrap items-center justify-between gap-3">
          <input v-model="activeDraft.draft.quiz_title" type="text" class="min-h-[44px] flex-1 rounded-xl border border-slate-300 px-3 text-sm font-bold" />
          <button type="button" class="min-h-[44px] rounded-xl bg-blue-600 px-5 text-sm font-semibold text-white" @click="saveAndCommit">
            Lưu &amp; Xuất bản thành Đề thi
          </button>
        </div>

        <div v-for="(q, idx) in activeDraft.draft.questions" :key="idx" class="rounded-xl border border-slate-200 p-4">
          <div class="flex items-center justify-between gap-2">
            <p class="text-sm font-bold text-slate-900">Câu {{ idx + 1 }}: {{ q.content }}</p>
            <label class="flex items-center gap-1.5 text-xs font-semibold text-emerald-700">
              <input v-model="q.answer_verified" type="checkbox" />
              Đã xác nhận đáp án
            </label>
          </div>
          <div class="mt-2 space-y-1">
            <label v-for="(opt, oi) in q.options" :key="oi" class="flex items-center gap-2 text-xs text-slate-700">
              <input v-model="opt.is_correct" type="checkbox" @change="q.answer_verified = q.options.some((o: any) => o.is_correct)" />
              <span>{{ opt.content }}</span>
            </label>
          </div>
        </div>
      </div>

      <section class="rounded-2xl border border-slate-200 bg-white p-5">
        <h2 class="mb-3 text-base font-bold text-slate-900">Lịch sử nhập đề ({{ imports.length }})</h2>
        <div v-for="imp in imports" :key="imp.public_id" class="flex items-center justify-between border-t border-slate-100 py-2 text-sm">
          <span>{{ imp.source_name }} · <span class="text-xs font-semibold text-blue-600">{{ imp.status }}</span></span>
          <button type="button" class="text-xs font-semibold text-slate-700 hover:underline" @click="openImport(imp.public_id)">Xem bản nháp</button>
        </div>
      </section>
    </div>
  </AppShell>
</template>

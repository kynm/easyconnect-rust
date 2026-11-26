<script setup lang="ts">
import { onMounted, ref } from 'vue'
import AppShell from '../components/AppShell.vue'
import { apiRequest } from '../services/api'

interface AssignmentItem {
  public_id: string
  title: string
  description: string | null
  class_name: string
  max_score: string
  submission_type: string
  assignment_type: string
  open_at: string | null
  due_at: string | null
  allow_late: boolean
  allow_resubmit: boolean
  status: string
  submission_status: string | null
  content: string | null
  score: string | null
  feedback: string | null
}

const assignments = ref<AssignmentItem[]>([])
const loading = ref(true)
const error = ref<string | null>(null)
const submitError = ref('')
const message = ref('')
const active = ref<string | null>(null)
const content = ref('')
const saving = ref(false)

async function load() {
  assignments.value = await apiRequest<AssignmentItem[]>('/api/v1/learning/assignments')
}

onMounted(async () => {
  try {
    await load()
  } catch (e: unknown) {
    error.value = e instanceof Error ? e.message : 'Không thể tải danh sách bài tập.'
  } finally {
    loading.value = false
  }
})

function acceptsText(item: AssignmentItem) {
  return item.assignment_type === 'HOMEWORK' && item.submission_type !== 'FILE'
}

function canSubmit(item: AssignmentItem) {
  const now = Date.now()
  return acceptsText(item) && item.status === 'PUBLISHED' &&
    (!item.open_at || now >= Date.parse(item.open_at)) &&
    (!item.due_at || item.allow_late || now <= Date.parse(item.due_at)) &&
    (!item.submission_status || (item.allow_resubmit && item.submission_status !== 'GRADED'))
}

function edit(item: AssignmentItem) {
  active.value = item.public_id
  content.value = item.content ?? ''
  submitError.value = ''
  message.value = ''
}

async function submit() {
  if (!active.value || saving.value) return
  submitError.value = ''
  saving.value = true
  try {
    await apiRequest(`/api/v1/submissions/${encodeURIComponent(active.value)}`, {
      method: 'POST', body: JSON.stringify({ content: content.value.trim() })
    })
    active.value = null
    message.value = 'Đã nộp bài thành công.'
    await load()
  } catch (e) {
    const text = e instanceof Error ? e.message : 'Không thể nộp bài.'
    if (active.value) submitError.value = text
    else error.value = text
  } finally {
    saving.value = false
  }
}
</script>

<template>
  <AppShell section="student">
    <div class="space-y-6">
      <header class="flex flex-wrap items-center justify-between gap-3">
        <div>
          <h1 class="text-xl font-extrabold text-slate-900 sm:text-2xl">Bài tập &amp; Đánh giá</h1>
        </div>
        <router-link
          to="/student/account"
          class="inline-flex min-h-[44px] items-center rounded-xl border border-slate-200 bg-white px-4 text-sm font-semibold text-slate-700"
        >
          Lịch sử kết quả →
        </router-link>
      </header>

      <p v-if="message" role="status" class="rounded-xl bg-emerald-50 p-3 text-sm text-emerald-800">{{ message }}</p>
      <div v-if="error" role="alert" class="rounded-2xl border border-red-200 bg-red-50 p-4 text-sm text-red-700">
        {{ error }}
      </div>
      <div v-else-if="loading" class="text-sm text-slate-500">Đang tải danh sách bài tập...</div>
      <div v-else-if="assignments.length === 0" class="rounded-2xl border border-slate-200 bg-white p-6 text-sm text-slate-500">
        Hiện chưa có bài tập nào được giao.
      </div>
      <div v-else class="grid grid-cols-1 gap-4 sm:grid-cols-2">
        <article
          v-for="item in assignments"
          :key="item.public_id"
          class="rounded-2xl border border-slate-200 bg-white p-5 shadow-sm"
        >
          <div class="flex items-start justify-between gap-2">
            <h2 class="font-bold text-slate-900">{{ item.title }}</h2>
            <span class="shrink-0 rounded-md bg-blue-50 px-2 py-0.5 text-xs font-semibold text-blue-700">
              {{ item.score !== null ? 'Đã chấm' : item.submission_status ? 'Đã nộp' : 'Chưa nộp' }}
            </span>
          </div>
          <p class="mt-1 text-sm text-slate-500">{{ item.class_name }} · {{ item.due_at ? new Date(item.due_at).toLocaleString('vi-VN') : 'Không giới hạn hạn nộp' }}</p>
          <p v-if="item.description" class="mt-2 whitespace-pre-wrap break-words text-sm text-slate-600">
            {{ item.description }}
          </p>
          <p class="mt-3 text-xs text-slate-500">Thang điểm: {{ item.max_score }}</p>
          <p v-if="item.score !== null" class="mt-2 font-semibold text-blue-700">Điểm: {{ item.score }}</p>
          <p v-if="item.feedback" class="mt-2 whitespace-pre-wrap break-words text-sm">Nhận xét: {{ item.feedback }}</p>
          <details v-if="item.content" class="mt-2 text-sm">
            <summary class="cursor-pointer">Xem bài đã nộp</summary>
            <p class="mt-2 whitespace-pre-wrap break-words">{{ item.content }}</p>
          </details>
          <button v-if="canSubmit(item) && active !== item.public_id" type="button" class="mt-2 min-h-[44px] font-semibold text-blue-700" @click="edit(item)">
            {{ item.submission_status ? 'Nộp lại' : 'Làm bài' }}
          </button>
          <p v-if="!acceptsText(item)" class="mt-2 text-sm text-slate-600">Bài tập yêu cầu nộp tệp.</p>
          <form v-if="active === item.public_id" class="mt-3 space-y-2" @submit.prevent="submit">
            <p v-if="submitError" role="alert" class="text-sm text-red-700">{{ submitError }}</p>
            <label class="block text-sm font-semibold">Nội dung bài làm
              <textarea v-model="content" rows="5" required maxlength="10000" class="mt-1 block w-full rounded-lg border p-2 font-normal" />
            </label>
            <button type="button" :disabled="saving" class="mr-2 min-h-[44px] rounded-lg border px-3" @click="active = null">Hủy</button>
            <button type="submit" :disabled="saving || !content.trim()" class="min-h-[44px] rounded-lg bg-blue-600 px-3 font-semibold text-white disabled:opacity-50">Nộp bài</button>
          </form>
        </article>
      </div>
    </div>
  </AppShell>
</template>

<script setup lang="ts">
import { nextTick, onMounted, ref } from 'vue'
import { useRoute } from 'vue-router'
import AppShell from '../components/AppShell.vue'
import { apiRequest, apiUpload } from '../services/api'

interface AssignmentItem {
  public_id: string
  title: string
  description: string | null
  instructions: string | null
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
  submission_public_id: string | null
  resubmission_locked: boolean
  content: string | null
  score: string | null
  feedback: string | null
  submitted_files: Array<{ public_id: string; filename: string; version: number }>
  prompt_files: Array<{ index: number; name: string }>
  feedback_files: Array<{ index: number; name: string }>
}

const assignments = ref<AssignmentItem[]>([])
const route = useRoute()
const loading = ref(true)
const error = ref<string | null>(null)
const submitError = ref('')
const message = ref('')
const active = ref<string | null>(null)
const content = ref('')
const attachments = ref<File[]>([])
let requestKey: string | null = null
const saving = ref(false)

async function load() {
  const classQuery = typeof route.query.class === 'string' && route.query.class ? `?class_public_id=${encodeURIComponent(route.query.class)}` : ''
  assignments.value = await apiRequest<AssignmentItem[]>(`/api/v1/learning/assignments${classQuery}`)
}

function statusBadge(item: AssignmentItem) {
  if (item.score !== null || item.submission_status === 'GRADED') return { label: 'Đã chấm', cls: 'bg-blue-50 text-blue-700' }
  if (item.submission_status === 'LATE') return { label: 'Nộp muộn', cls: 'bg-amber-100 text-amber-800' }
  if (item.submission_status) return { label: 'Đã nộp', cls: 'bg-emerald-50 text-emerald-700' }
  if (item.due_at && Date.parse(item.due_at) < Date.now()) return { label: 'Quá hạn', cls: 'bg-red-100 text-red-700' }
  return { label: 'Chưa nộp', cls: 'bg-slate-100 text-slate-700' }
}

function closedReason(item: AssignmentItem) {
  const now = Date.now()
  if (item.status !== 'PUBLISHED') return 'Bài tập đã đóng.'
  if (item.open_at && now < Date.parse(item.open_at)) return 'Chưa đến thời gian mở nộp bài.'
  if (item.due_at && !item.allow_late && now > Date.parse(item.due_at)) return 'Đã quá hạn nộp bài.'
  if (item.submission_status === 'GRADED') return 'Bài đã được chấm điểm.'
  if (item.submission_status && (!item.allow_resubmit || item.resubmission_locked)) return 'Bài tập không cho phép nộp lại.'
  return ''
}

onMounted(async () => {
  try {
    await load()
  } catch (e: unknown) {
    error.value = e instanceof Error ? e.message : 'Không thể tải danh sách bài tập.'
  } finally {
    loading.value = false
  }
  if (typeof route.query.publication === 'string') {
    await nextTick()
    document.getElementById(`assignment-${route.query.publication}`)?.focus()
  }
})

function acceptsText(item: AssignmentItem) {
  return item.assignment_type === 'HOMEWORK' && ['TEXT', 'ONLINE_TEXT', 'BOTH', 'ALL'].includes(item.submission_type)
}

function acceptsFiles(item: AssignmentItem) {
  return item.assignment_type === 'ESSAY' || ['FILE', 'FILE_UPLOAD', 'BOTH', 'ALL'].includes(item.submission_type)
}

function canSubmit(item: AssignmentItem) {
  const now = Date.now()
  return (acceptsText(item) || acceptsFiles(item)) && item.status === 'PUBLISHED' &&
    (!item.open_at || now >= Date.parse(item.open_at)) &&
    (!item.due_at || item.allow_late || now <= Date.parse(item.due_at)) &&
    (!item.submission_status || (item.allow_resubmit && !item.resubmission_locked && item.submission_status !== 'GRADED'))
}

function edit(item: AssignmentItem) {
  active.value = item.public_id
  content.value = item.content ?? ''
  attachments.value = []
  requestKey = null
  submitError.value = ''
  message.value = ''
}

function selectFiles(event: Event) {
  attachments.value = Array.from((event.target as HTMLInputElement).files ?? [])
  requestKey = null
}

async function submit(item: AssignmentItem) {
  if (!active.value || saving.value) return
  submitError.value = ''
  saving.value = true
  try {
    const publication = encodeURIComponent(active.value)
    if (attachments.value.length) {
      const maxFiles = item.assignment_type === 'ESSAY' ? 5 : 10
      if (attachments.value.length > maxFiles) throw new Error(`Chọn tối đa ${maxFiles} tệp.`)
      const body = new FormData()
      requestKey ??= crypto.randomUUID()
      body.set('request_key', requestKey)
      if (acceptsText(item)) body.set('content', content.value.trim())
      for (const file of attachments.value) body.append('file', file)
      await apiUpload(`/api/v1/assignments/${publication}/submissions/upload`, body)
    } else {
      await apiRequest(`/api/v1/submissions/${publication}`, {
        method: 'POST', body: JSON.stringify({ content: content.value.trim() })
      })
    }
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
          :id="`assignment-${item.public_id}`"
          :key="item.public_id"
          tabindex="-1"
          class="scroll-mt-20 rounded-2xl border border-slate-200 bg-white p-5 shadow-sm"
        >
          <div class="flex items-start justify-between gap-2">
            <h2 class="font-bold text-slate-900">{{ item.title }}</h2>
            <span class="shrink-0 rounded-md px-2 py-0.5 text-xs font-semibold" :class="statusBadge(item).cls">
              {{ statusBadge(item).label }}
            </span>
          </div>
          <p class="mt-1 text-sm text-slate-500">{{ item.class_name }} · {{ item.due_at ? new Date(item.due_at).toLocaleString('vi-VN') : 'Không giới hạn hạn nộp' }}</p>
          <p v-if="item.description" class="mt-2 whitespace-pre-wrap break-words text-sm text-slate-600">
            {{ item.description }}
          </p>
          <p v-if="item.instructions" class="mt-2 whitespace-pre-wrap break-words text-sm">{{ item.instructions }}</p>
          <ul v-if="item.prompt_files.length" class="mt-2 space-y-1 text-sm">
            <li v-for="file in item.prompt_files" :key="file.index">
              <a :href="`/api/v1/assignment-publications/${item.public_id}/files/${file.index}`" class="break-all text-blue-700 underline">Tệp đề {{ file.name }}</a>
            </li>
          </ul>
          <p class="mt-3 text-xs text-slate-500">Thang điểm: {{ item.max_score }}</p>
          <p v-if="item.score !== null" class="mt-2 font-semibold text-blue-700">Điểm: {{ item.score }}</p>
          <p v-if="item.feedback" class="mt-2 whitespace-pre-wrap break-words text-sm">Nhận xét: {{ item.feedback }}</p>
          <ul v-if="item.feedback_files.length && item.submission_public_id" class="mt-2 space-y-1 text-sm">
            <li v-for="file in item.feedback_files" :key="file.index">
              <a :href="`/api/v1/essay-submissions/${item.submission_public_id}/feedback/${file.index}`" class="break-all text-blue-700 underline">Phản hồi {{ file.name }}</a>
            </li>
          </ul>
          <details v-if="item.content || item.submitted_files.length" class="mt-2 text-sm">
            <summary class="cursor-pointer">Xem bài đã nộp</summary>
            <p class="mt-2 whitespace-pre-wrap break-words">{{ item.content }}</p>
            <ul v-if="item.submitted_files.length" class="mt-2 space-y-1">
              <li v-for="file in item.submitted_files" :key="file.public_id">
                <a :href="`/api/v1/submission-files/${file.public_id}/download`" class="break-all text-blue-700 underline">{{ file.filename }}</a>
              </li>
            </ul>
          </details>
          <button v-if="canSubmit(item) && active !== item.public_id" type="button" class="mt-2 min-h-[44px] font-semibold text-blue-700" @click="edit(item)">
            {{ item.submission_status ? 'Nộp lại' : 'Làm bài' }}
          </button>
          <p v-else-if="!canSubmit(item) && closedReason(item)" class="mt-2 text-xs text-slate-500">{{ closedReason(item) }}</p>
          <p v-if="!acceptsText(item)" class="mt-2 text-sm text-slate-600">Bài tập yêu cầu nộp tệp.</p>
          <form v-if="active === item.public_id" class="mt-3 space-y-2" @submit.prevent="submit(item)">
            <p v-if="submitError" role="alert" class="text-sm text-red-700">{{ submitError }}</p>
            <label v-if="acceptsText(item)" class="block text-sm font-semibold">Nội dung bài làm
              <textarea v-model="content" rows="5" :required="!attachments.length" maxlength="10000" class="mt-1 block w-full rounded-lg border p-2 font-normal" @input="requestKey = null" />
            </label>
            <label v-if="acceptsFiles(item)" class="block text-sm font-semibold">
              Tệp bài làm
              <input type="file" multiple :required="!acceptsText(item)" :accept="item.assignment_type === 'ESSAY' ? '.pdf,.doc,.docx,.jpg,.jpeg,.png,.webp' : 'audio/*,image/*,video/*,.pdf,.doc,.docx,.xls,.xlsx,.ppt,.pptx,.zip,.rar,.7z'"
                class="mt-1 block min-h-[44px] w-full rounded-lg border px-2 py-2 text-xs font-normal" @change="selectFiles" />
            </label>
            <ul v-if="attachments.length" class="space-y-1 text-xs">
              <li v-for="(file, idx) in attachments" :key="`${file.name}-${idx}`" class="flex items-center justify-between gap-2 rounded-lg bg-slate-50 px-2.5 py-1">
                <span class="min-w-0 truncate">{{ file.name }}</span>
                <button type="button" class="min-h-[32px] shrink-0 px-2 font-semibold text-red-700" @click="attachments.splice(idx, 1)">✕</button>
              </li>
            </ul>
            <button type="button" :disabled="saving" class="mr-2 min-h-[44px] rounded-lg border px-3" @click="active = null">Hủy</button>
            <button type="submit" :disabled="saving || (!attachments.length && (!acceptsText(item) || !content.trim()))" class="min-h-[44px] rounded-lg bg-blue-600 px-3 font-semibold text-white disabled:opacity-50">Nộp bài</button>
          </form>
        </article>
      </div>
    </div>
  </AppShell>
</template>

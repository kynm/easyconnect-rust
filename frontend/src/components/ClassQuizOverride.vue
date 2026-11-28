<script setup lang="ts">
import { ref } from 'vue'
import { apiRequest } from '../services/api'

const props = defineProps<{
  quiz: { public_id: string; quiz_title: string; duration_minutes: number; attempt_limit: number }
  students: { user_public_id: string; name: string }[]
}>()
interface Override {
  student_public_id: string
  student_name: string
  duration_minutes: number | null
  attempt_limit: number | null
  reason: string | null
}
const dialog = ref<HTMLDialogElement>()
const records = ref<Override[]>([])
const form = ref({ student_public_id: '', extra_minutes: 15, extra_attempts: 1, reason: '' })
const status = ref('')
const error = ref('')
const busy = ref(false)
const field = 'min-h-[44px] w-full rounded-xl border border-slate-300 px-3 text-sm'
const button = 'min-h-[44px] rounded-xl border border-slate-300 px-3 text-sm font-semibold disabled:opacity-50'
const endpoint = () => `/api/v1/quiz-assignments/${encodeURIComponent(props.quiz.public_id)}/overrides`

async function open() {
  status.value = ''
  error.value = ''
  records.value = []
  form.value = { student_public_id: '', extra_minutes: 15, extra_attempts: 1, reason: '' }
  dialog.value?.showModal()
  busy.value = true
  try {
    records.value = await apiRequest<Override[]>(endpoint(), { cache: 'no-store' })
  } catch (cause) {
    error.value = cause instanceof Error ? cause.message : 'Không thể tải cấu hình bù giờ.'
  } finally {
    busy.value = false
  }
}

function choose() {
  const prior = records.value.find(row => row.student_public_id === form.value.student_public_id)
  if (prior) {
    form.value.extra_minutes = Math.max(1, (prior.duration_minutes ?? props.quiz.duration_minutes) - props.quiz.duration_minutes)
    form.value.extra_attempts = Math.max(0, (prior.attempt_limit ?? props.quiz.attempt_limit) - props.quiz.attempt_limit)
    form.value.reason = prior.reason ?? ''
  } else {
    Object.assign(form.value, { extra_minutes: 15, extra_attempts: 1, reason: '' })
  }
}

async function save() {
  if (busy.value) return
  busy.value = true
  status.value = ''
  error.value = ''
  try {
    await apiRequest(endpoint(), { method: 'POST', body: JSON.stringify(form.value) })
    status.value = 'Đã lưu cấu hình bù giờ.'
    records.value = await apiRequest<Override[]>(endpoint(), { cache: 'no-store' })
  } catch (cause) {
    error.value = cause instanceof Error ? cause.message : 'Không thể lưu cấu hình bù giờ.'
  } finally {
    busy.value = false
  }
}

async function removeOverride(studentPublicId: string) {
  if (busy.value) return
  busy.value = true
  status.value = ''
  error.value = ''
  try {
    await apiRequest(`${endpoint()}/${encodeURIComponent(studentPublicId)}`, { method: 'DELETE' })
    status.value = 'Đã xóa cấu hình bù giờ.'
    records.value = records.value.filter(r => r.student_public_id !== studentPublicId)
  } catch (cause) {
    error.value = cause instanceof Error ? cause.message : 'Không thể xóa cấu hình bù giờ.'
  } finally {
    busy.value = false
  }
}
</script>

<template>
  <div>
    <button type="button" :class="button" aria-haspopup="dialog" @click="open">Bù giờ cho học sinh</button>
    <dialog ref="dialog" :aria-labelledby="`quiz-override-${quiz.public_id}`" class="m-auto max-h-[90vh] w-[calc(100%-2rem)] max-w-lg space-y-4 overflow-y-auto rounded-2xl bg-white p-4 shadow-xl backdrop:bg-slate-900/50" @cancel="busy && $event.preventDefault()">
      <header class="flex items-start justify-between gap-2">
        <div class="min-w-0">
          <h3 :id="`quiz-override-${quiz.public_id}`" class="font-bold">Bù giờ cho học sinh</h3>
          <p class="break-words text-sm text-slate-600">{{ quiz.quiz_title }}</p>
        </div>
        <button type="button" :class="button" :disabled="busy" @click="dialog?.close()">Đóng</button>
      </header>
      <form class="grid gap-3 sm:grid-cols-2" @submit.prevent="save">
        <label class="grid gap-1 text-sm sm:col-span-2">Học sinh
          <select v-model="form.student_public_id" :class="field" required @change="choose">
            <option value="">Chọn học sinh</option>
            <option v-for="student in students" :key="student.user_public_id" :value="student.user_public_id">{{ student.name }}</option>
          </select>
        </label>
        <label class="grid gap-1 text-sm">Số phút thêm <input v-model.number="form.extra_minutes" type="number" min="1" :max="1440 - quiz.duration_minutes" :class="field" required></label>
        <label class="grid gap-1 text-sm">Số lượt thêm <input v-model.number="form.extra_attempts" type="number" min="0" :max="65535 - quiz.attempt_limit" :class="field" required></label>
        <label class="grid gap-1 text-sm sm:col-span-2">Lý do <input v-model.trim="form.reason" maxlength="255" :class="field"></label>
        <button type="submit" :class="[button, 'bg-blue-700 text-white']" :disabled="busy">Lưu bù giờ</button>
      </form>
      <p v-if="status" role="status" class="text-sm text-emerald-800">{{ status }}</p>
      <p v-if="error" role="alert" class="text-sm text-red-700">{{ error }}</p>
      <ul v-if="records.length" class="divide-y divide-slate-200">
        <li v-for="row in records" :key="row.student_public_id" class="flex flex-wrap items-center justify-between gap-2 py-2 text-sm">
          <span><strong>{{ row.student_name }}</strong> · {{ row.duration_minutes ?? quiz.duration_minutes }} phút · {{ row.attempt_limit ?? quiz.attempt_limit }} lượt</span>
          <button type="button" :disabled="busy" class="min-h-[44px] rounded-lg border border-red-200 px-2.5 text-xs font-semibold text-red-700" @click="removeOverride(row.student_public_id)">Xóa</button>
        </li>
      </ul>
    </dialog>
  </div>
</template>

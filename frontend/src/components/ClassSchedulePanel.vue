<script setup lang="ts">
import { ref } from 'vue'
import { apiRequest } from '../services/api'

interface ScheduleFields {
  day_of_week: number
  start_time: string
  end_time: string
  room: string | null
  note: string | null
}
interface Schedule extends ScheduleFields {
  public_id: string
  specific_date: string | null
  schedule_type: string
}

const props = defineProps<{ endpoint: string; editable: boolean }>()
const dialog = ref<HTMLDialogElement>()
const rows = ref<Schedule[]>([])
const draft = ref<(ScheduleFields & { key: number })[]>([])
const editing = ref(false)
const loading = ref(false)
const busy = ref(false)
const error = ref('')
const message = ref('')
const dayNames = ['Thứ hai', 'Thứ ba', 'Thứ tư', 'Thứ năm', 'Thứ sáu', 'Thứ bảy', 'Chủ nhật']
const button = 'min-h-[44px] rounded-xl border border-slate-300 px-3 text-sm font-semibold disabled:opacity-50'
const field = 'min-h-[44px] min-w-0 w-full rounded-xl border border-slate-300 px-3 py-2 text-sm'
let key = 0

async function load() {
  loading.value = true
  error.value = ''
  try {
    rows.value = await apiRequest<Schedule[]>(`${props.endpoint}/schedules`)
  } catch (cause) {
    error.value = cause instanceof Error ? cause.message : 'Không thể tải lịch học.'
  } finally {
    loading.value = false
  }
}

function open() {
  editing.value = false
  message.value = ''
  dialog.value?.showModal()
  void load()
}

function edit() {
  error.value = ''
  message.value = ''
  editing.value = true
  draft.value = rows.value.filter(row => row.schedule_type === 'REGULAR' && !row.specific_date)
    .map(row => ({
      key: key++, day_of_week: row.day_of_week, start_time: row.start_time,
      end_time: row.end_time, room: row.room, note: row.note,
    }))
}

function add() {
  draft.value.push({ key: key++, day_of_week: 2, start_time: '08:00', end_time: '09:00', room: '', note: '' })
}

async function save() {
  if (busy.value) return
  busy.value = true
  error.value = ''
  message.value = ''
  try {
    rows.value = await apiRequest<Schedule[]>(`${props.endpoint}/schedules`, {
      method: 'PATCH',
      body: JSON.stringify({ schedules: draft.value }),
    })
    editing.value = false
    message.value = 'Đã cập nhật lịch học.'
  } catch (cause) {
    error.value = cause instanceof Error ? cause.message : 'Không thể lưu lịch học.'
  } finally {
    busy.value = false
  }
}
</script>

<template>
  <div>
    <button type="button" class="min-h-[44px] rounded-xl bg-white px-4 text-sm font-bold text-slate-700 hover:bg-slate-50" @click="open">Lịch học</button>
    <dialog ref="dialog" aria-labelledby="class-schedule-title" class="m-auto max-h-[90vh] w-[calc(100%-2rem)] max-w-2xl space-y-4 overflow-y-auto rounded-2xl bg-white p-4 shadow-xl backdrop:bg-slate-900/50 sm:p-6" @cancel="busy && $event.preventDefault()">
      <header class="flex flex-wrap items-center justify-between gap-2">
        <h2 id="class-schedule-title" class="font-bold">Lịch học của lớp</h2>
        <button type="button" :class="button" :disabled="busy" @click="dialog?.close()">Đóng</button>
      </header>
      <p v-if="loading" role="status" class="text-sm text-slate-600">Đang tải lịch học…</p>
      <p v-if="message" role="status" class="text-sm text-emerald-800">{{ message }}</p>
      <p v-if="error" role="alert" class="text-sm text-red-700">
        {{ error }}
        <button v-if="!editing" type="button" :class="button" @click="load">Thử lại</button>
      </p>
      <form v-if="editing" class="space-y-3" @submit.prevent="save">
        <fieldset v-for="(row, index) in draft" :key="row.key" :disabled="busy" class="grid gap-2 rounded-xl border p-3 sm:grid-cols-3">
          <legend class="px-1 text-sm font-semibold">Buổi học {{ index + 1 }}</legend>
          <label class="grid gap-1 text-sm">Thứ trong tuần
            <select v-model.number="row.day_of_week" :class="field">
              <option v-for="(day, i) in dayNames" :key="day" :value="i + 2">{{ day }}</option>
            </select>
          </label>
          <label class="grid gap-1 text-sm">Bắt đầu <input v-model="row.start_time" type="time" required :class="field"></label>
          <label class="grid gap-1 text-sm">Kết thúc <input v-model="row.end_time" type="time" required :class="field"></label>
          <label class="grid gap-1 text-sm">Phòng học <input v-model.trim="row.room" :class="field" maxlength="100"></label>
          <label class="grid gap-1 text-sm sm:col-span-2">Ghi chú <input v-model.trim="row.note" :class="field" maxlength="255"></label>
          <button type="button" :class="[button, 'justify-self-start text-red-700']" @click="draft.splice(index, 1)">Bỏ buổi học</button>
        </fieldset>
        <footer class="flex flex-wrap gap-2">
          <button type="button" :class="button" :disabled="busy || draft.length >= 100" @click="add">Thêm buổi học</button>
          <button type="submit" :class="[button, 'bg-blue-700 text-white']" :disabled="busy">Lưu lịch học</button>
          <button type="button" :class="button" :disabled="busy" @click="editing = false; error = ''">Hủy</button>
        </footer>
      </form>
      <template v-else-if="!loading && !error">
        <p v-if="!rows.length" class="text-sm text-slate-600">Lớp chưa có lịch học.</p>
        <ul v-else class="divide-y divide-slate-200">
          <li v-for="row in rows" :key="row.public_id" class="py-2 text-sm">
            <p class="font-semibold">{{ row.specific_date?.split('-').reverse().join('/') ?? dayNames[row.day_of_week - 2] }} · {{ row.start_time }}–{{ row.end_time }}</p>
            <p v-if="row.room || row.note" class="break-words text-slate-600">{{ [row.room, row.note].filter(Boolean).join(' · ') }}</p>
          </li>
        </ul>
        <button v-if="editable" type="button" :class="button" @click="edit">Sửa lịch hằng tuần</button>
      </template>
    </dialog>
  </div>
</template>

<script setup lang="ts">
import { ref } from 'vue'
import { apiRequest } from '../services/api'

const props = defineProps<{ endpoint: string; phase: string; labels: Record<string, string> }>()
interface Cell {
  item_public_id: string
  status: string
  score: string | null
  feedback: string | null
  is_published: boolean
}
interface Matrix {
  stage_title: string
  sub_items: { public_id: string; title: string }[]
  rows: { student_public_id: string; student_name: string; progress_percent: number; items: Cell[] }[]
}
const dialog = ref<HTMLDialogElement>()
const data = ref<Matrix>()
const busy = ref(false)
const error = ref('')
const button = 'min-h-[44px] rounded-lg border border-slate-300 px-3 text-sm font-semibold'

async function open() {
  dialog.value?.showModal()
  busy.value = true
  data.value = undefined
  error.value = ''
  try {
    data.value = await apiRequest<Matrix>(`${props.endpoint}/${encodeURIComponent(props.phase)}/matrix`, { cache: 'no-store' })
  } catch (cause) {
    error.value = cause instanceof Error ? cause.message : 'Không thể tải ma trận lộ trình.'
  } finally {
    busy.value = false
  }
}

function cellLabel(cell: Cell) {
  return [props.labels[cell.status] ?? cell.status, cell.score, !cell.is_published && cell.status !== 'NOT_ASSESSED' ? 'Nháp' : null].filter(Boolean).join(' · ')
}
</script>

<template>
  <div>
    <button type="button" :class="button" @click="open">Ma trận lộ trình</button>
    <dialog ref="dialog" :aria-labelledby="`roadmap-matrix-${phase}`" class="m-auto max-h-[90vh] w-[calc(100%-2rem)] max-w-5xl space-y-3 rounded-2xl bg-white p-4 shadow-xl backdrop:bg-slate-900/50">
      <header class="flex flex-wrap items-center justify-between gap-2">
        <div><h3 :id="`roadmap-matrix-${phase}`" class="font-bold">Ma trận lộ trình</h3><p v-if="data" class="text-sm">{{ data.stage_title }}</p></div>
        <button type="button" :class="button" @click="dialog?.close()">Đóng</button>
      </header>
      <p v-if="busy" role="status" class="text-sm">Đang tải ma trận…</p>
      <p v-else-if="error" role="alert" class="text-sm text-red-700">{{ error }}</p>
      <p v-else-if="!data?.rows.length || !data.sub_items.length" class="text-sm text-slate-600">Chưa có học sinh hoặc mục học để hiển thị.</p>
      <div v-else tabindex="0" class="max-h-[65vh] overflow-auto rounded-lg border" aria-label="Bảng đánh giá cuộn ngang">
        <table class="min-w-full border-collapse text-left text-sm">
          <thead class="sticky top-0 bg-slate-100">
            <tr>
              <th scope="col" class="min-w-36 p-3">Học sinh</th><th scope="col" class="p-3">Tiến độ</th>
              <th v-for="item in data.sub_items" :key="item.public_id" scope="col" class="min-w-36 p-3">{{ item.title }}</th>
            </tr>
          </thead>
          <tbody>
            <tr v-for="row in data.rows" :key="row.student_public_id" class="border-t align-top">
              <th scope="row" class="p-3">{{ row.student_name }}</th>
              <td class="p-3">{{ row.progress_percent }}%</td>
              <td v-for="item in data.sub_items" :key="item.public_id" class="p-3">
                <template v-for="cell in row.items.filter(value => value.item_public_id === item.public_id)" :key="cell.item_public_id">
                  <p>{{ cellLabel(cell) }}</p><p v-if="cell.feedback" class="mt-1 whitespace-pre-wrap break-words text-slate-600">{{ cell.feedback }}</p>
                </template>
                <span v-if="!row.items.some(value => value.item_public_id === item.public_id)" class="text-slate-500">Chưa giao</span>
              </td>
            </tr>
          </tbody>
        </table>
      </div>
    </dialog>
  </div>
</template>

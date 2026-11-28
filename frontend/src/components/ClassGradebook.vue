<script setup lang="ts">
import { onMounted, ref } from 'vue'
import { apiRequest } from '../services/api'

interface Header {
  public_id: string
  title: string
  kind: 'HOMEWORK' | 'ESSAY' | 'QUIZ'
  max_score: string
}

interface GradebookRow {
  student_public_id: string
  student_name: string
  student_email?: string | null
  student_avatar_url?: string | null
  cells: { score: string | null; status: string }[]
  overall_average: string
}

function fmtScore(val: string | number) {
  const n = Number(val)
  return Number.isNaN(n) ? String(val) : String(Number(n.toFixed(2)))
}

interface Pagination {
  current_page: number
  last_page: number
}

const props = defineProps<{ classId: string }>()
const headers = ref<Header[]>([])
const rows = ref<GradebookRow[]>([])
const pagination = ref<Pagination>({ current_page: 1, last_page: 1 })
const loading = ref(false)
const error = ref('')

async function load(page: number) {
  loading.value = true
  error.value = ''
  try {
    const response = await apiRequest<{ headers: Header[]; rows: GradebookRow[]; pagination: Pagination }>(
      `/api/v1/classes/${encodeURIComponent(props.classId)}/gradebook/details?page=${page}`
    )
    headers.value = response.headers
    rows.value = response.rows
    pagination.value = response.pagination
  } catch (e) {
    error.value = e instanceof Error ? e.message : 'Không thể tải bảng điểm.'
  } finally {
    loading.value = false
  }
}

onMounted(() => load(1))
const kindLabels = { HOMEWORK: 'Bài tập', ESSAY: 'Kiểm tra tự luận', QUIZ: 'Kiểm tra' }
</script>

<template>
  <section class="rounded-2xl border border-slate-200 bg-white p-4 sm:p-5">
    <h2 id="class-gradebook-title" class="text-lg font-bold">Bảng tổng hợp điểm số</h2>
    <p v-if="error" role="alert" class="mt-3 text-sm text-red-700">{{ error }}</p>
    <p v-else-if="loading" role="status" class="mt-3 text-sm text-slate-600">Đang tải bảng điểm…</p>
    <p v-else-if="!rows.length" class="mt-3 text-sm text-slate-600">Chưa có học sinh trong bảng điểm.</p>
    <p v-else-if="!headers.length" class="mt-3 text-sm text-slate-600">Chưa có bài tập hoặc bài kiểm tra trong bảng điểm.</p>
    <div v-else tabindex="0" role="region" aria-labelledby="class-gradebook-title" class="mt-3 overflow-x-auto">
      <table class="w-full text-left text-sm">
        <thead class="bg-slate-50">
          <tr>
            <th scope="col" class="sticky left-0 z-10 min-w-28 bg-slate-50 p-3">Học sinh</th>
            <th v-for="header in headers" :key="`${header.kind}-${header.public_id}`" scope="col"
              class="min-w-28 break-words p-3 text-center" :class="{ 'bg-blue-50 text-blue-900': header.kind === 'QUIZ' }">
              {{ header.title }}
              <span class="block whitespace-nowrap text-xs font-normal text-slate-600">{{ kindLabels[header.kind] }} · {{ Number(header.max_score) }}đ</span>
            </th>
            <th scope="col" class="whitespace-nowrap bg-blue-50 p-3 text-center text-blue-800">Điểm TB</th>
          </tr>
        </thead>
        <tbody>
          <tr v-for="student in rows" :key="student.student_public_id" class="border-t border-slate-100">
            <th scope="row" class="sticky left-0 z-10 max-w-44 break-words bg-white p-3 text-left font-semibold">
              <div class="flex items-center gap-2">
                <img v-if="student.student_avatar_url" :src="student.student_avatar_url" alt="" class="h-7 w-7 shrink-0 rounded-full object-cover" />
                <span v-else class="inline-flex h-7 w-7 shrink-0 items-center justify-center rounded-full bg-blue-100 text-xs font-bold text-blue-700">{{ student.student_name.slice(0, 1).toUpperCase() }}</span>
                <div class="min-w-0">
                  <div class="truncate">{{ student.student_name }}</div>
                  <div v-if="student.student_email" class="truncate text-xs font-normal text-slate-500">{{ student.student_email }}</div>
                </div>
              </div>
            </th>
            <td v-for="(cell, index) in student.cells" :key="index" class="p-3 text-center"
              :class="{ 'bg-blue-50/50': headers[index]?.kind === 'QUIZ' }">
              <strong v-if="cell.score !== null">{{ fmtScore(cell.score) }}</strong>
              <span v-else-if="cell.status === 'SUBMITTED'" class="whitespace-nowrap rounded bg-amber-50 px-1.5 py-0.5 text-xs text-amber-800">Chờ chấm</span>
              <span v-else aria-label="Chưa có điểm">—</span>
            </td>
            <td class="bg-blue-50/50 p-3 text-center font-bold text-blue-800">{{ fmtScore(student.overall_average) }}</td>
          </tr>
        </tbody>
      </table>
    </div>
    <nav v-if="pagination.last_page > 1" aria-label="Phân trang bảng điểm" class="mt-3 flex flex-wrap items-center gap-2 text-sm">
      <button type="button" :disabled="loading || pagination.current_page === 1" class="min-h-[44px] rounded-lg border px-3 disabled:opacity-50" @click="load(pagination.current_page - 1)">Trang trước</button>
      <span>Trang {{ pagination.current_page }} / {{ pagination.last_page }}</span>
      <button type="button" :disabled="loading || pagination.current_page === pagination.last_page" class="min-h-[44px] rounded-lg border px-3 disabled:opacity-50" @click="load(pagination.current_page + 1)">Trang sau</button>
    </nav>
  </section>
</template>

<script setup lang="ts">
import { onMounted, ref } from 'vue'
import { apiResponse } from '../services/api'

interface GradebookRow {
  student_public_id: string
  student_name: string
  completed_quizzes: number
  avg_quiz_score: string | null
  graded_assignments: number
  avg_assignment_score: string | null
}

interface Pagination {
  current_page: number
  last_page: number
}

const props = defineProps<{ classId: string }>()
const rows = ref<GradebookRow[]>([])
const pagination = ref<Pagination>({ current_page: 1, last_page: 1 })
const loading = ref(false)
const error = ref('')

async function load(page: number) {
  loading.value = true
  error.value = ''
  try {
    const response = await apiResponse<GradebookRow[], Pagination>(
      `/api/v1/classes/${encodeURIComponent(props.classId)}/gradebook?page=${page}`
    )
    rows.value = response.data
    if (response.meta) pagination.value = response.meta
  } catch (e) {
    error.value = e instanceof Error ? e.message : 'Không thể tải bảng điểm.'
  } finally {
    loading.value = false
  }
}

onMounted(() => load(1))
</script>

<template>
  <section class="rounded-2xl border border-slate-200 bg-white p-4 sm:p-5">
    <h2 id="class-gradebook-title" class="text-lg font-bold">Bảng điểm lớp học</h2>
    <p v-if="error" role="alert" class="mt-3 text-sm text-red-700">{{ error }}</p>
    <p v-else-if="loading" role="status" class="mt-3 text-sm text-slate-600">Đang tải bảng điểm…</p>
    <p v-else-if="!rows.length" class="mt-3 text-sm text-slate-600">Chưa có học sinh trong bảng điểm.</p>
    <div v-else tabindex="0" role="region" aria-labelledby="class-gradebook-title" class="mt-3 overflow-x-auto">
      <table class="w-full min-w-[34rem] text-left text-sm">
        <thead class="bg-slate-50">
          <tr>
            <th scope="col" class="p-3">Học sinh</th>
            <th scope="col" class="p-3">Đã thi</th>
            <th scope="col" class="p-3">Điểm thi TB</th>
            <th scope="col" class="p-3">Bài đã chấm</th>
            <th scope="col" class="p-3">Điểm bài tập TB</th>
          </tr>
        </thead>
        <tbody>
          <tr v-for="student in rows" :key="student.student_public_id" class="border-t border-slate-100">
            <th scope="row" class="p-3 font-semibold">{{ student.student_name }}</th>
            <td class="p-3">{{ student.completed_quizzes }}</td>
            <td class="p-3">{{ student.avg_quiz_score ?? '—' }}</td>
            <td class="p-3">{{ student.graded_assignments }}</td>
            <td class="p-3">{{ student.avg_assignment_score ?? '—' }}</td>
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

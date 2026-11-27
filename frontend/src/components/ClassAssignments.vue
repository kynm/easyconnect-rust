<script setup lang="ts">
import { ref, watch } from 'vue'
import { apiRequest } from '../services/api'

export interface ClassHomework {
  public_id: string
  assignment_public_id: string
  class_name: string
  title: string
  description: string | null
  max_score: string
  submission_type: string
  due_at: string | null
  assignment_scope: 'all' | 'selected'
  status: string
  can_manage: boolean
  target_count: number
  submitted_count: number
  graded_count: number
  late_count: number
}

interface StudentHomework {
  public_id: string
  title: string
  description: string | null
  due_at: string | null
  assignment_type: string
  submission_status: string | null
}

const props = defineProps<{ classId: string; teacher: boolean }>()
const emit = defineEmits<{ count: [value: number] }>()
const homework = ref<(ClassHomework | StudentHomework)[]>([])
const loading = ref(true)
const error = ref('')
const dates = new Intl.DateTimeFormat('vi-VN', { dateStyle: 'short', timeStyle: 'short' })

async function load() {
  loading.value = true
  error.value = ''
  try {
    const classId = encodeURIComponent(props.classId)
    homework.value = props.teacher
      ? await apiRequest<ClassHomework[]>(`/api/v1/classes/${classId}/assignments`)
      : (await apiRequest<StudentHomework[]>(`/api/v1/learning/assignments?class_public_id=${classId}`))
          .filter(item => item.assignment_type === 'HOMEWORK')
    emit('count', homework.value.length)
  } catch (cause) {
    error.value = cause instanceof Error ? cause.message : 'Không thể tải bài tập của lớp.'
  } finally {
    loading.value = false
  }
}

watch(() => [props.classId, props.teacher], load, { immediate: true })

function status(item: StudentHomework) {
  if (item.submission_status === 'GRADED') return 'Đã chấm'
  if (item.submission_status === 'LATE') return 'Nộp muộn'
  if (item.submission_status) return 'Đã nộp'
  return item.due_at && new Date(item.due_at).getTime() < Date.now() ? 'Chưa nộp · Đã quá hạn' : 'Chưa nộp'
}
</script>

<template>
  <section class="space-y-4 rounded-2xl border border-slate-200 bg-white p-4 shadow-sm sm:p-5" :aria-busy="loading">
    <header class="flex flex-wrap items-center justify-between gap-2">
      <h2 class="font-bold text-slate-900">Bài tập đã giao</h2>
      <RouterLink v-if="teacher" :to="{ path: '/teacher/assignments', query: { class: classId } }" class="inline-flex min-h-[44px] items-center rounded-xl bg-blue-50 px-3 text-sm font-semibold text-blue-700">Kho bài tập</RouterLink>
    </header>
    <p v-if="loading" role="status" class="text-sm text-slate-600">Đang tải bài tập…</p>
    <div v-else-if="error" role="alert" class="text-sm text-red-700">{{ error }}
      <button type="button" class="min-h-[44px] px-2 font-semibold underline" @click="load">Thử lại</button>
    </div>
    <p v-else-if="!homework.length" class="text-sm text-slate-600">Chưa có bài tập được giao.</p>
    <ul v-else class="divide-y divide-slate-200">
      <li v-for="item in homework" :key="item.public_id" class="space-y-2 py-4">
        <h3 class="break-words font-semibold text-slate-900">{{ item.title }}</h3>
        <p class="text-sm text-slate-600">Hạn nộp {{ item.due_at ? dates.format(new Date(item.due_at)) : 'không giới hạn' }}</p>
        <p v-if="item.description" class="whitespace-pre-wrap break-words text-sm text-slate-700">{{ item.description }}</p>
        <template v-if="'target_count' in item">
          <div class="flex flex-wrap gap-x-4 gap-y-1 text-sm text-slate-700">
            <span>Đã nộp {{ item.submitted_count }}/{{ item.target_count }}</span>
            <span>Đã chấm {{ item.graded_count }}</span>
            <span v-if="item.late_count">Nộp muộn {{ item.late_count }}</span>
            <span>Chưa nộp {{ Math.max(0, item.target_count - item.submitted_count) }}</span>
          </div>
          <RouterLink :to="{ path: '/teacher/assignments', query: { class: classId, publication: item.public_id } }" class="inline-flex min-h-[44px] items-center font-semibold text-blue-700">Xem bài nộp</RouterLink>
        </template>
        <template v-else>
          <p class="text-sm text-slate-700">{{ status(item) }}</p>
          <RouterLink :to="{ path: '/student/assignments', query: { class: classId, publication: item.public_id } }" class="inline-flex min-h-[44px] items-center font-semibold text-blue-700">Mở bài tập</RouterLink>
        </template>
      </li>
    </ul>
  </section>
</template>

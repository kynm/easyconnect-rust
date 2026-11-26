<script setup lang="ts">
import { onMounted, ref } from 'vue'
import { apiRequest } from '../services/api'

interface AssignmentItem {
  public_id: string
  title: string
  description: string | null
  topic: string | null
  max_score: string
  submission_type: string
  assignment_type: string
}

const assignments = ref<AssignmentItem[]>([])
const loading = ref(true)
const error = ref<string | null>(null)

onMounted(async () => {
  try {
    assignments.value = await apiRequest<AssignmentItem[]>('/api/v1/assignments')
  } catch (e: unknown) {
    error.value = e instanceof Error ? e.message : 'Không thể tải danh sách bài tập.'
  } finally {
    loading.value = false
  }
})
</script>

<template>
  <div class="min-h-screen bg-slate-50 px-4 py-6">
    <div class="mx-auto max-w-5xl">
      <header class="mb-6 flex items-center justify-between">
        <div>
          <h1 class="text-xl font-extrabold text-slate-900 sm:text-2xl">Bài tập của tôi</h1>
          <p class="text-sm text-slate-500">Thay thế hoàn toàn cổng Portal cũ bằng giao diện Vue 3 độc lập</p>
        </div>
        <router-link
          to="/student/dashboard"
          class="inline-flex min-h-[44px] items-center rounded-xl border border-slate-200 bg-white px-4 text-sm font-semibold text-slate-700"
        >
          ← Trang chủ
        </router-link>
      </header>

      <div v-if="error" class="rounded-2xl border border-red-200 bg-red-50 p-4 text-sm text-red-700">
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
            <span class="rounded-md bg-blue-50 px-2 py-0.5 text-xs font-semibold text-blue-700">
              {{ item.assignment_type }}
            </span>
          </div>
          <p v-if="item.description" class="mt-2 line-clamp-2 text-sm text-slate-600">
            {{ item.description }}
          </p>
          <p class="mt-3 text-xs text-slate-500">Thang điểm: {{ item.max_score }}</p>
        </article>
      </div>
    </div>
  </div>
</template>

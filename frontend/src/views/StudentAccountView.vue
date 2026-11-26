<script setup lang="ts">
import { onMounted, ref } from 'vue'
import AppShell from '../components/AppShell.vue'
import { useAuthStore } from '../stores/auth'
import { apiRequest } from '../services/api'

interface LearningResults {
  quiz_attempts: Array<{
    attempt_public_id: string
    quiz_title: string
    class_public_id: string
    class_name: string
    status: string
    final_score: string | null
    submitted_at: string | null
  }>
  assignment_submissions: Array<{
    submission_public_id: string
    assignment_title: string
    class_public_id: string
    class_name: string
    status: string
    score: string | null
    feedback: string | null
  }>
}

const auth = useAuthStore()
const results = ref<LearningResults | null>(null)
const loading = ref(true)

onMounted(async () => {
  if (!auth.loaded) await auth.fetchSession()
  try {
    results.value = await apiRequest<LearningResults>('/api/v1/learning/results')
  } finally {
    loading.value = false
  }
})
</script>

<template>
  <AppShell section="student">
    <div class="space-y-6">
      <div class="ec-banner-gradient rounded-2xl p-6">
        <h1 class="text-2xl font-extrabold text-slate-900">Hồ sơ &amp; Kết quả học tập độc lập</h1>
        <p class="mt-1 text-sm text-slate-700">
          {{ auth.user?.name }} · Email: {{ auth.user?.email || 'Chưa cập nhật' }}
        </p>
      </div>

      <div v-if="loading" class="text-sm text-slate-500">Đang tải dữ liệu học tập...</div>

      <template v-else-if="results">
        <section class="rounded-2xl border border-slate-200 bg-white p-6 shadow-sm">
          <h2 class="mb-4 text-lg font-bold text-slate-900">Lịch sử bài thi trắc nghiệm ({{ results.quiz_attempts.length }})</h2>
          <div v-if="results.quiz_attempts.length === 0" class="text-sm text-slate-500">Chưa có lượt làm bài thi nào.</div>
          <div v-else class="overflow-x-auto">
            <table class="min-w-full text-left text-sm">
              <thead class="border-b border-slate-200 text-xs uppercase text-slate-500">
                <tr>
                  <th class="py-2 pr-4">Đề kiểm tra</th>
                  <th class="py-2 pr-4">Lớp</th>
                  <th class="py-2 pr-4">Trạng thái</th>
                  <th class="py-2">Điểm</th>
                </tr>
              </thead>
              <tbody class="divide-y divide-slate-100">
                <tr v-for="a in results.quiz_attempts" :key="a.attempt_public_id">
                  <td class="py-2.5 pr-4 font-semibold text-slate-900">
                    <router-link v-if="a.status !== 'IN_PROGRESS'" :to="`/student/attempts/${a.attempt_public_id}/review`" class="text-blue-700 underline-offset-4 hover:underline">{{ a.quiz_title }}</router-link>
                    <span v-else>{{ a.quiz_title }}</span>
                  </td>
                  <td class="py-2.5 pr-4 text-slate-600">{{ a.class_name }}</td>
                  <td class="py-2.5 pr-4 text-xs">{{ a.status }}</td>
                  <td class="py-2.5 font-bold text-blue-600">{{ a.final_score ?? (a.status === 'IN_PROGRESS' ? 'Đang làm' : 'Chưa công bố') }}</td>
                </tr>
              </tbody>
            </table>
          </div>
        </section>

        <section class="rounded-2xl border border-slate-200 bg-white p-6 shadow-sm">
          <h2 class="mb-4 text-lg font-bold text-slate-900">Bài tập đã nộp ({{ results.assignment_submissions.length }})</h2>
          <div v-if="results.assignment_submissions.length === 0" class="text-sm text-slate-500">Chưa có bài nộp nào.</div>
          <div v-else class="space-y-3">
            <div v-for="s in results.assignment_submissions" :key="s.submission_public_id" class="rounded-xl border border-slate-200 p-4">
              <div class="flex flex-wrap items-center justify-between gap-2">
                <p class="font-bold text-slate-900">{{ s.assignment_title }} — {{ s.class_name }}</p>
                <span class="rounded-lg bg-blue-50 px-2.5 py-1 text-xs font-bold text-blue-700">
                  {{ s.score ? `Điểm: ${s.score}` : s.status }}
                </span>
              </div>
              <p v-if="s.feedback" class="mt-2 text-xs text-slate-600">Nhận xét: {{ s.feedback }}</p>
            </div>
          </div>
        </section>
      </template>
    </div>
  </AppShell>
</template>

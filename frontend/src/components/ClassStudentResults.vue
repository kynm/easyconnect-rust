<script setup lang="ts">
import { computed, onMounted, ref } from 'vue'
import { apiRequest } from '../services/api'

interface AttemptRow {
  public_id: string
  assignment_public_id: string
  quiz_title: string
  attempt_number: number
  status: string
  started_at: string
  submitted_at: string | null
  final_score: string | null
  total_score: string
}

interface AssignmentRow {
  publication_public_id: string
  title: string
  assignment_type: string
  max_score: string
  due_at: string | null
  submission_status: string | null
  score: string | null
  feedback: string | null
  submitted_at: string | null
}

interface TrendPoint {
  label: string
  kind: string
  score_10: string
  date: string | null
}

interface ResultsPayload {
  class_public_id: string
  quiz_attempts: AttemptRow[]
  assignments: AssignmentRow[]
  score_trend: TrendPoint[]
  stats: {
    avg_score_10: string | null
    hw_completed: number
    hw_total: number
    hw_completion_rate: number
    pending_overdue_count: number
    due_soon_count: number
  }
}

const props = defineProps<{ classId: string }>()
const data = ref<ResultsPayload | null>(null)
const loading = ref(true)
const error = ref('')
const testFilter = ref<'ALL' | 'QUIZ' | 'ESSAY'>('ALL')
const hwFilter = ref<'ALL' | 'PENDING' | 'SUBMITTED' | 'GRADED'>('ALL')
const dateFormat = new Intl.DateTimeFormat('vi-VN', { dateStyle: 'short', timeStyle: 'short' })

function fmtScore(val: string | number | null | undefined) {
  if (val === null || val === undefined) return '—'
  const n = Number(val)
  return Number.isNaN(n) ? String(val) : String(Number(n.toFixed(2)))
}

async function load() {
  loading.value = true
  error.value = ''
  try {
    data.value = await apiRequest<ResultsPayload>(`/api/v1/learning/results/${encodeURIComponent(props.classId)}`, { cache: 'no-store' })
  } catch (cause) {
    error.value = cause instanceof Error ? cause.message : 'Không thể tải kết quả học tập.'
  } finally {
    loading.value = false
  }
}

onMounted(load)

const tests = computed(() => {
  if (!data.value) return []
  const quizzes = testFilter.value === 'ESSAY' ? [] : data.value.quiz_attempts.map(a => ({
    key: `q-${a.public_id}`,
    kind: 'QUIZ' as const,
    title: a.quiz_title,
    subtitle: `Lần ${a.attempt_number}`,
    score: a.final_score,
    maxScore: a.total_score,
    date: a.submitted_at ?? a.started_at,
    status: a.status,
    reviewTo: `/student/attempts/${a.public_id}/review`,
  }))
  const essays = testFilter.value === 'QUIZ' ? [] : data.value.assignments
    .filter(a => a.assignment_type === 'ESSAY')
    .map(e => ({
      key: `e-${e.publication_public_id}`,
      kind: 'ESSAY' as const,
      title: e.title,
      subtitle: 'Tự luận nộp file',
      score: e.score,
      maxScore: e.max_score,
      date: e.submitted_at ?? e.due_at,
      status: e.submission_status ?? 'NOT_SUBMITTED',
      reviewTo: `/student/assignments?class=${encodeURIComponent(props.classId)}&publication=${encodeURIComponent(e.publication_public_id)}`,
    }))
  return [...quizzes, ...essays]
})

const homeworks = computed(() => {
  if (!data.value) return []
  return data.value.assignments
    .filter(a => a.assignment_type === 'HOMEWORK')
    .filter(a => {
      if (hwFilter.value === 'ALL') return true
      if (hwFilter.value === 'GRADED') return a.score !== null || a.submission_status === 'GRADED'
      if (hwFilter.value === 'SUBMITTED') return Boolean(a.submission_status) && a.score === null && a.submission_status !== 'GRADED'
      return !a.submission_status
    })
})

const trendPoints = computed(() => {
  const pts = (data.value?.score_trend ?? []).slice(0, 12).reverse()
  if (pts.length < 2) return []
  const w = 520
  const h = 140
  const padX = 24
  const padY = 16
  return pts.map((pt, idx) => {
    const x = padX + (idx / (pts.length - 1)) * (w - padX * 2)
    const val = Math.max(0, Math.min(10, Number(pt.score_10) || 0))
    const y = h - padY - (val / 10) * (h - padY * 2)
    return { ...pt, x, y, val }
  })
})

const polylinePoints = computed(() => trendPoints.value.map(p => `${p.x.toFixed(1)},${p.y.toFixed(1)}`).join(' '))

function resetFilters() {
  testFilter.value = 'ALL'
  hwFilter.value = 'ALL'
}
</script>

<template>
  <section class="space-y-4" aria-label="Kết quả học tập">
    <p v-if="loading" role="status" class="text-sm text-slate-600">Đang tải kết quả học tập…</p>
    <div v-else-if="error" role="alert" class="rounded-2xl border border-red-200 bg-red-50 p-4 text-sm text-red-700">
      {{ error }}
      <button type="button" class="ml-2 min-h-[44px] font-semibold underline" @click="load">Thử lại</button>
    </div>
    <template v-else-if="data">
      <div class="grid grid-cols-2 gap-3 lg:grid-cols-4">
        <div class="rounded-2xl border border-slate-200 bg-white p-4 shadow-sm">
          <p class="text-xs font-semibold text-slate-500">Điểm trung bình</p>
          <p class="mt-1 text-2xl font-extrabold text-blue-700">{{ data.stats.avg_score_10 !== null ? `${fmtScore(data.stats.avg_score_10)} / 10` : '—' }}</p>
        </div>
        <div class="rounded-2xl border border-slate-200 bg-white p-4 shadow-sm">
          <p class="text-xs font-semibold text-slate-500">Hoàn thành bài tập</p>
          <p class="mt-1 text-2xl font-extrabold text-emerald-700">{{ data.stats.hw_completion_rate }}%</p>
          <p class="text-xs text-slate-500">{{ data.stats.hw_completed }}/{{ data.stats.hw_total }} bài</p>
        </div>
        <div class="rounded-2xl border border-slate-200 bg-white p-4 shadow-sm">
          <p class="text-xs font-semibold text-slate-500">Quá hạn chưa nộp</p>
          <p class="mt-1 text-2xl font-extrabold" :class="data.stats.pending_overdue_count ? 'text-red-600' : 'text-slate-900'">{{ data.stats.pending_overdue_count }}</p>
        </div>
        <div class="rounded-2xl border border-slate-200 bg-white p-4 shadow-sm">
          <p class="text-xs font-semibold text-slate-500">Sắp đến hạn (3 ngày)</p>
          <p class="mt-1 text-2xl font-extrabold" :class="data.stats.due_soon_count ? 'text-amber-600' : 'text-slate-900'">{{ data.stats.due_soon_count }}</p>
        </div>
      </div>

      <div v-if="trendPoints.length >= 2" class="rounded-2xl border border-slate-200 bg-white p-4 shadow-sm sm:p-5">
        <h2 class="text-sm font-bold text-slate-900">Biểu đồ xu hướng điểm (thang 10)</h2>
        <div class="mt-3 overflow-x-auto">
          <svg viewBox="0 0 520 140" class="h-36 w-full min-w-[320px]" role="img" aria-label="Biểu đồ xu hướng điểm số">
            <line x1="24" y1="16" x2="496" y2="16" stroke="#e2e8f0" stroke-dasharray="3 3" />
            <line x1="24" y1="70" x2="496" y2="70" stroke="#e2e8f0" stroke-dasharray="3 3" />
            <line x1="24" y1="124" x2="496" y2="124" stroke="#cbd5e1" />
            <polyline :points="polylinePoints" fill="none" stroke="#2563eb" stroke-width="2.5" stroke-linejoin="round" stroke-linecap="round" />
            <g v-for="(pt, i) in trendPoints" :key="i">
              <circle :cx="pt.x" :cy="pt.y" r="4.5" fill="#1d4ed8">
                <title>{{ pt.label }}: {{ fmtScore(pt.score_10) }}/10</title>
              </circle>
              <text :x="pt.x" :y="Math.max(12, pt.y - 8)" text-anchor="middle" font-size="10" fill="#334155">{{ fmtScore(pt.score_10) }}</text>
            </g>
          </svg>
        </div>
      </div>

      <div class="flex flex-wrap items-center gap-3 rounded-2xl border border-slate-200 bg-white p-4 shadow-sm">
        <label class="text-sm font-semibold text-slate-700">
          Kiểm tra:
          <select v-model="testFilter" class="ml-1 min-h-[44px] rounded-xl border border-slate-300 px-3 text-sm font-normal">
            <option value="ALL">Tất cả</option>
            <option value="QUIZ">Trắc nghiệm</option>
            <option value="ESSAY">Tự luận</option>
          </select>
        </label>
        <label class="text-sm font-semibold text-slate-700">
          Bài tập:
          <select v-model="hwFilter" class="ml-1 min-h-[44px] rounded-xl border border-slate-300 px-3 text-sm font-normal">
            <option value="ALL">Tất cả</option>
            <option value="PENDING">Chưa nộp</option>
            <option value="SUBMITTED">Đã nộp (chờ chấm)</option>
            <option value="GRADED">Đã chấm</option>
          </select>
        </label>
        <button v-if="testFilter !== 'ALL' || hwFilter !== 'ALL'" type="button" class="min-h-[44px] rounded-xl border border-slate-300 px-3 text-sm font-semibold text-slate-700" @click="resetFilters">Đặt lại bộ lọc</button>
      </div>

      <div class="grid gap-4 lg:grid-cols-2">
        <div class="space-y-3 rounded-2xl border border-slate-200 bg-white p-4 shadow-sm sm:p-5">
          <h2 class="font-bold text-slate-900">Bài kiểm tra ({{ tests.length }})</h2>
          <p v-if="!tests.length" class="text-sm text-slate-600">Chưa có kết quả bài kiểm tra.</p>
          <ul v-else class="divide-y divide-slate-100">
            <li v-for="t in tests" :key="t.key" class="flex flex-wrap items-center justify-between gap-2 py-3 text-sm">
              <div class="min-w-0">
                <p class="font-semibold text-slate-900">{{ t.title }}</p>
                <p class="text-xs text-slate-500">{{ t.subtitle }}<span v-if="t.date"> · {{ dateFormat.format(new Date(t.date)) }}</span></p>
              </div>
              <div class="flex items-center gap-3">
                <strong v-if="t.score !== null" class="text-blue-700">{{ fmtScore(t.score) }} / {{ fmtScore(t.maxScore) }}</strong>
                <span v-else class="rounded bg-amber-50 px-2 py-0.5 text-xs font-semibold text-amber-800">Chờ công bố</span>
                <RouterLink :to="t.reviewTo" class="inline-flex min-h-[44px] items-center font-semibold text-blue-700">Xem</RouterLink>
              </div>
            </li>
          </ul>
        </div>

        <div class="space-y-3 rounded-2xl border border-slate-200 bg-white p-4 shadow-sm sm:p-5">
          <h2 class="font-bold text-slate-900">Bài tập về nhà ({{ homeworks.length }})</h2>
          <p v-if="!homeworks.length" class="text-sm text-slate-600">Không có bài tập phù hợp bộ lọc.</p>
          <ul v-else class="divide-y divide-slate-100">
            <li v-for="hw in homeworks" :key="hw.publication_public_id" class="space-y-1 py-3 text-sm">
              <div class="flex flex-wrap items-center justify-between gap-2">
                <p class="font-semibold text-slate-900">{{ hw.title }}</p>
                <strong v-if="hw.score !== null" class="text-blue-700">{{ fmtScore(hw.score) }} / {{ fmtScore(hw.max_score) }}</strong>
                <span v-else-if="hw.submission_status === 'LATE'" class="rounded bg-amber-100 px-2 py-0.5 text-xs font-semibold text-amber-800">Nộp muộn</span>
                <span v-else-if="hw.submission_status" class="rounded bg-emerald-100 px-2 py-0.5 text-xs font-semibold text-emerald-800">Đã nộp</span>
                <span v-else-if="hw.due_at && Date.parse(hw.due_at) < Date.now()" class="rounded bg-red-100 px-2 py-0.5 text-xs font-semibold text-red-700">Quá hạn</span>
                <span v-else class="rounded bg-slate-100 px-2 py-0.5 text-xs font-semibold text-slate-700">Chưa nộp</span>
              </div>
              <p v-if="hw.due_at" class="text-xs text-slate-500">Hạn nộp: {{ dateFormat.format(new Date(hw.due_at)) }}</p>
              <p v-if="hw.feedback" class="rounded-lg bg-slate-50 p-2 text-xs text-slate-700">Nhận xét: {{ hw.feedback }}</p>
              <RouterLink :to="{ path: '/student/assignments', query: { class: classId, publication: hw.publication_public_id } }" class="inline-flex min-h-[44px] items-center text-xs font-semibold text-blue-700">Mở bài tập →</RouterLink>
            </li>
          </ul>
        </div>
      </div>
    </template>
  </section>
</template>

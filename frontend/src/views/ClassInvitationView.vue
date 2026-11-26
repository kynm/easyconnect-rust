<script setup lang="ts">
import { computed, ref, watch } from 'vue'
import { WORKSPACE_ICONS } from '../data/workspaceIcons'
import '../assets/class-invitation.css'
import { useRoute, useRouter } from 'vue-router'
import { apiRequest } from '../services/api'
import { useAuthStore } from '../stores/auth'

interface PublicInvite {
  class_public_id: string
  class_name: string
  subject: string | null
  grade: string | null
  school_year: string | null
  description: string | null
  teacher_name: string
  approval_mode: string
  is_archived: boolean
  is_expired: boolean
  is_full: boolean
  schedules: Array<{ day_of_week: number; start_time: string; end_time: string; room: string | null }>
  roadmaps: Array<{ title: string; note: string | null; expected_completion_date: string | null }>
}

const route = useRoute()
const router = useRouter()
const auth = useAuthStore()
const token = computed(() => String(route.params.token || ''))
const returnToInvite = computed(() => ({ path: '/login', query: { redirect: route.path } }))

const invite = ref<PublicInvite | null>(null)
const error = ref<string | null>(null)
const joinError = ref<string | null>(null)
const statusMsg = ref<string | null>(null)
const joining = ref(false)

const unavailable = computed(() => {
  if (invite.value?.is_archived) return 'Lớp đã lưu trữ'
  if (invite.value?.is_expired) return 'Liên kết đã hết hạn'
  if (invite.value?.is_full) return 'Lớp đã đủ sĩ số'
  return null
})

function dayLabel(day: number) {
  return day === 8 ? 'Chủ Nhật' : (day >= 2 && day <= 7 ? `Thứ ${day}` : 'Buổi học')
}

function displayDate(date: string) {
  const [year, month, day] = date.split('-')
  return `${day}/${month}/${year}`
}

watch(token, async (value, _, cleanup) => {
  const request = new AbortController()
  cleanup(() => request.abort())
  invite.value = null
  error.value = null
  joinError.value = null
  statusMsg.value = null
  try {
    const details = await apiRequest<PublicInvite>(`/api/public/classes/${encodeURIComponent(value)}`, { signal: request.signal })
    if (!request.signal.aborted) invite.value = details
    if (!auth.loaded) await auth.fetchSession()
  } catch (e: unknown) {
    if (!request.signal.aborted) error.value = e instanceof Error ? e.message : 'Liên kết tham gia lớp học không tồn tại hoặc đã hết hạn.'
  }
}, { immediate: true })

async function onAcceptInvite() {
  if (!auth.user) {
    await router.push(returnToInvite.value)
    return
  }
  const activeToken = token.value
  joining.value = true
  joinError.value = null
  try {
    const res = await apiRequest<{ membership_status: string; class_public_id: string }>(
      `/api/classes/${encodeURIComponent(activeToken)}/join`,
      { method: 'POST' }
    )
    if (token.value !== activeToken) return
    if (res.membership_status === 'ACTIVE') {
      await router.push(`/student/classes/${res.class_public_id}`)
    } else {
      statusMsg.value = 'Đã gửi yêu cầu tham gia lớp học. Vui lòng chờ giáo viên phê duyệt.'
    }
  } catch (e: unknown) {
    if (token.value === activeToken) joinError.value = e instanceof Error ? e.message : 'Không thể tham gia lớp học.'
  } finally {
    joining.value = false
  }
}
</script>

<template>
  <div class="invitation-page">
    <header class="invitation-header flex w-full items-center justify-between">
      <RouterLink to="/" class="flex items-center gap-2.5">
        <img src="/images/logo-ui.webp" alt="" class="h-8 w-8 object-contain" />
        <span class="text-lg font-extrabold tracking-tight text-slate-900">Easy<span class="text-blue-600">Connect</span></span>
      </RouterLink>
      <span v-if="auth.user" class="max-w-[140px] truncate text-sm font-bold text-slate-900">{{ auth.user.name }}</span>
      <RouterLink v-else :to="returnToInvite" class="rounded-lg px-3 text-sm font-bold text-blue-600 hover:bg-blue-50">Đăng nhập</RouterLink>
    </header>

    <main v-if="error" class="mx-auto mt-10 max-w-md rounded-3xl border border-slate-200 bg-white p-6 text-center shadow-xl sm:p-8">
      <h1 class="text-xl font-extrabold text-slate-900">Liên kết không khả dụng</h1>
      <p class="mt-3 text-sm leading-relaxed text-slate-600" role="alert">{{ error }}</p>
      <RouterLink to="/" class="mt-5 inline-flex min-h-[44px] items-center rounded-xl bg-blue-600 px-4 font-bold text-white hover:bg-blue-700">Về trang chủ EasyConnect</RouterLink>
    </main>
    <p v-else-if="!invite" role="status" class="p-6 text-center text-sm text-slate-600">Đang tải lời mời tham gia lớp…</p>
    <main v-else class="invitation-main">
      <section class="invitation-banner" aria-label="Banner lớp học">
        <div class="invitation-banner-brand">
          <img class="invitation-banner-photo" src="/images/student-study-hero.webp" alt="" width="1536" height="1024" fetchpriority="high" />
          <div class="invitation-banner-copy">
            <span class="invitation-welcome">Chào mừng bạn đến với</span>
            <strong>{{ invite.class_name }}</strong>
            <span class="invitation-banner-motto">Học vui – Tiến bộ mỗi ngày!</span>
            <small><img src="/images/logo-ui.webp" alt="" width="24" height="24" /> EasyConnect</small>
          </div>
        </div>
      </section>
      <section class="invitation-intro">
        <span class="invitation-class-symbol" aria-hidden="true">
          <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linejoin="round"><path d="m2 8 10-5 10 5-10 5L2 8Zm4 3v6l6 4 6-4v-6M2 8v9" /></svg>
        </span>
        <h1>{{ invite.class_name }}</h1>
        <p>Giáo viên phụ trách: <strong>{{ invite.teacher_name }}</strong></p>
        <div class="invitation-badges">
          <span v-if="invite.subject">{{ invite.subject }}</span>
          <span v-if="invite.grade">Khối lớp: {{ invite.grade }}</span>
          <span class="invitation-mode">Chế độ tham gia: {{ invite.approval_mode === 'AUTO_APPROVE' ? 'Tự động tham gia' : 'Giáo viên duyệt' }}</span>
        </div>
      </section>
      <div class="invitation-grid">
        <section class="invitation-card invitation-info-card">
          <h2><span class="invitation-icon" aria-hidden="true"><svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path :d="WORKSPACE_ICONS.assignments" /></svg></span> Thông tin lớp học</h2>
          <dl class="invitation-details">
            <div><dt>Môn học</dt><dd>{{ invite.subject || 'Đang cập nhật' }}</dd></div>
            <div v-if="invite.grade"><dt>Khối lớp</dt><dd>{{ invite.grade }}</dd></div>
            <div v-if="invite.school_year"><dt>Năm học</dt><dd>{{ invite.school_year }}</dd></div>
            <div v-if="invite.description"><dt>Mô tả</dt><dd class="invitation-description">{{ invite.description }}</dd></div>
          </dl>
        </section>
        <section class="invitation-card invitation-schedule-card">
          <h2><span class="invitation-icon" aria-hidden="true"><svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path :d="WORKSPACE_ICONS.schedule" /></svg></span> Lịch học</h2>
          <ul v-if="invite.schedules.length">
            <li v-for="(schedule, index) in invite.schedules" :key="index" class="invitation-schedule">
              <span class="invitation-day">{{ dayLabel(schedule.day_of_week) }}</span>
              <strong>{{ schedule.start_time }} – {{ schedule.end_time }}</strong>
              <small v-if="schedule.room">{{ schedule.room }}</small>
            </li>
          </ul>
          <p v-else class="invitation-empty">Lịch học đang được cập nhật</p>
        </section>
        <section class="invitation-card invitation-teacher-card">
          <h2><span class="invitation-icon" aria-hidden="true"><svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path :d="WORKSPACE_ICONS.account" /></svg></span> Giáo viên giảng dạy</h2>
          <div class="invitation-teacher">
            <span class="grid h-10 w-10 shrink-0 place-items-center rounded-full bg-violet-100 font-bold text-violet-700" aria-hidden="true">{{ invite.teacher_name.slice(0, 1).toLocaleUpperCase('vi') }}</span>
            <div><h3>{{ invite.teacher_name }}</h3><p>Giáo viên phụ trách</p></div>
          </div>
        </section>
        <section class="invitation-card invitation-roadmap-card">
          <h2><span class="invitation-icon" aria-hidden="true"><svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path :d="WORKSPACE_ICONS.classes" /></svg></span> Lộ trình học</h2>
          <ol v-if="invite.roadmaps.length" class="invitation-timeline">
            <li v-for="(phase, index) in invite.roadmaps" :key="index">
              <span class="invitation-phase-number" aria-hidden="true">{{ index + 1 }}</span>
              <div>
                <span class="invitation-phase-label">Giai đoạn {{ index + 1 }}</span>
                <h3>{{ phase.title }}</h3>
                <p v-if="phase.note" class="invitation-description">{{ phase.note }}</p>
                <small v-if="phase.expected_completion_date">Dự kiến: {{ displayDate(phase.expected_completion_date) }}</small>
              </div>
            </li>
          </ol>
          <p v-else class="invitation-empty">Chưa có lộ trình được công bố.</p>
        </section>
      </div>
      <section class="invitation-card invitation-actions" aria-label="Tham gia lớp học">
        <div class="space-y-3">
          <p v-if="joinError" class="invitation-alert invitation-alert-error" role="alert">{{ joinError }}</p>
          <p v-if="statusMsg" class="invitation-alert invitation-alert-success" role="status">{{ statusMsg }}</p>
          <button type="button" :disabled="joining || Boolean(unavailable) || Boolean(statusMsg)"
            class="min-h-[44px] w-full rounded-xl bg-blue-600 px-4 py-3 text-sm font-bold text-white hover:bg-blue-700 disabled:opacity-60"
            @click="onAcceptInvite">
            {{ unavailable || (statusMsg ? 'Đã gửi yêu cầu' : joining ? 'Đang xử lý…' : auth.user ? 'Tham gia lớp học' : 'Đăng nhập để tham gia') }}
          </button>
        </div>
      </section>
    </main>
    <footer class="invitation-footer">EasyConnect</footer>
  </div>
</template>

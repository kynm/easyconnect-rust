<script setup lang="ts">
import { onMounted, ref } from 'vue'
import { useRoute, useRouter } from 'vue-router'
import PublicShell from '../components/PublicShell.vue'
import { apiRequest } from '../services/api'
import { useAuthStore } from '../stores/auth'

interface PublicInvite {
  class_public_id: string
  class_name: string
  subject: string | null
  grade: string | null
  description: string | null
  teacher_name: string
  approval_mode: string
  is_archived: boolean
  is_expired: boolean
  is_full: boolean
  roadmaps: Array<{ title: string; note: string | null }>
}

const route = useRoute()
const router = useRouter()
const auth = useAuthStore()
const token = String(route.params.token || '')

const invite = ref<PublicInvite | null>(null)
const error = ref<string | null>(null)
const statusMsg = ref<string | null>(null)
const joining = ref(false)

onMounted(async () => {
  try {
    invite.value = await apiRequest<PublicInvite>(`/api/public/classes/${encodeURIComponent(token)}`)
    if (!auth.loaded) await auth.fetchSession()
  } catch (e: unknown) {
    error.value = e instanceof Error ? e.message : 'Liên kết tham gia lớp học không tồn tại hoặc đã hết hạn.'
  }
})

async function onAcceptInvite() {
  if (!auth.user) {
    await router.push({ path: '/login', query: { redirect: route.fullPath } })
    return
  }
  joining.value = true
  try {
    const res = await apiRequest<{ membership_status: string; class_public_id: string }>(
      `/api/classes/${encodeURIComponent(token)}/join`,
      { method: 'POST' }
    )
    if (res.membership_status === 'ACTIVE') {
      await router.push(`/student/classes/${res.class_public_id}`)
    } else {
      statusMsg.value = 'Đã gửi yêu cầu tham gia lớp học. Vui lòng chờ giáo viên phê duyệt.'
    }
  } catch (e: unknown) {
    error.value = e instanceof Error ? e.message : 'Không thể tham gia lớp học.'
  } finally {
    joining.value = false
  }
}
</script>

<template>
  <PublicShell>
    <div class="mx-auto max-w-3xl px-4 py-10">
      <div v-if="error" class="rounded-2xl border border-red-200 bg-white p-8 text-center shadow-sm">
        <h1 class="text-xl font-bold text-slate-900">Liên kết không khả dụng</h1>
        <p class="mt-2 text-sm text-red-600">{{ error }}</p>
      </div>

      <div v-else-if="invite" class="space-y-6">
        <section class="ec-banner-gradient rounded-2xl p-6 shadow-sm sm:p-8">
          <span class="rounded-full bg-blue-100 px-3 py-1 text-xs font-bold text-blue-700">
            Lời mời tham gia lớp học
          </span>
          <h1 class="mt-3 text-2xl font-extrabold text-slate-900 sm:text-3xl">{{ invite.class_name }}</h1>
          <p class="mt-2 text-sm text-slate-700">
            Giáo viên: <strong>{{ invite.teacher_name }}</strong>
            <span v-if="invite.subject"> · Môn {{ invite.subject }}</span>
            <span v-if="invite.grade"> · Khối {{ invite.grade }}</span>
          </p>
          <p v-if="invite.description" class="mt-3 whitespace-pre-wrap text-sm text-slate-600">
            {{ invite.description }}
          </p>

          <div v-if="statusMsg" class="mt-4 rounded-xl border border-emerald-200 bg-emerald-50 p-3 text-sm text-emerald-800">
            {{ statusMsg }}
          </div>

          <div class="mt-6">
            <button
              type="button"
              :disabled="joining || invite.is_archived || invite.is_expired || invite.is_full"
              class="min-h-[44px] rounded-xl bg-blue-600 px-6 text-sm font-semibold text-white hover:bg-blue-700 disabled:opacity-50"
              @click="onAcceptInvite"
            >
              {{
                invite.is_expired
                  ? 'Liên kết đã hết hạn'
                  : invite.is_full
                    ? 'Lớp đã đủ sĩ số'
                    : auth.user
                      ? joining
                        ? 'Đang xử lý...'
                        : 'Tham gia lớp học'
                      : 'Đăng nhập để tham gia'
              }}
            </button>
          </div>
        </section>

        <section v-if="invite.roadmaps.length" class="rounded-2xl border border-slate-200 bg-white p-6 shadow-sm">
          <h2 class="text-base font-bold text-slate-900">Lộ trình dự kiến</h2>
          <ul class="mt-3 space-y-2 text-sm text-slate-700">
            <li v-for="(r, idx) in invite.roadmaps" :key="idx" class="rounded-xl border border-slate-100 p-3">
              <strong>{{ r.title }}</strong>
              <p v-if="r.note" class="mt-1 whitespace-pre-wrap text-xs text-slate-500">{{ r.note }}</p>
            </li>
          </ul>
        </section>
      </div>
    </div>
  </PublicShell>
</template>

<script setup lang="ts">
import { ref } from 'vue'
import { useRouter } from 'vue-router'
import { useAuthStore } from '../stores/auth'
import { apiRequest, type AuthUser } from '../services/api'

const auth = useAuthStore()
const router = useRouter()
const name = ref(auth.user?.name || '')
const role = ref<'TEACHER' | 'STUDENT'>('TEACHER')
const saving = ref(false)
const error = ref<string | null>(null)

async function submitOnboarding() {
  saving.value = true
  error.value = null
  try {
    const user = await apiRequest<AuthUser>('/api/v1/onboarding', {
      method: 'POST',
      body: JSON.stringify({ role: role.value, name: name.value })
    })
    auth.user = user
    await auth.fetchWorkspaces()
    await router.push(role.value === 'TEACHER' ? '/teacher/dashboard' : '/student/dashboard')
  } catch (e: unknown) {
    error.value = e instanceof Error ? e.message : 'Không thể hoàn tất thiết lập.'
  } finally {
    saving.value = false
  }
}
</script>

<template>
  <div class="flex min-h-screen items-center justify-center bg-slate-50 px-4 py-10">
    <div class="w-full max-w-lg rounded-2xl border border-slate-200 bg-white p-6 shadow-sm sm:p-8">
      <img src="/images/logo-ui.webp" alt="EasyConnect" class="h-10 w-auto" />
      <h1 class="mt-4 text-2xl font-extrabold text-slate-900">Hoàn tất hồ sơ EasyConnect</h1>
      <p class="mt-1 text-sm text-slate-600">Chọn không gian làm việc khởi tạo cho tài khoản của bạn.</p>

      <div v-if="error" class="mt-4 rounded-xl border border-red-200 bg-red-50 p-3 text-sm text-red-700">
        {{ error }}
      </div>

      <form class="mt-6 space-y-5" @submit.prevent="submitOnboarding">
        <div>
          <label class="mb-1.5 block text-sm font-semibold text-slate-700" for="onb-name">Họ và tên hiển thị</label>
          <input
            id="onb-name"
            v-model="name"
            type="text"
            required
            class="min-h-[44px] w-full rounded-xl border border-slate-300 px-3.5 text-sm"
          />
        </div>

        <div class="grid grid-cols-1 gap-3 sm:grid-cols-2">
          <button
            type="button"
            class="rounded-2xl border p-4 text-left transition"
            :class="role === 'TEACHER' ? 'border-blue-600 bg-blue-50' : 'border-slate-200 bg-white'"
            @click="role = 'TEACHER'"
          >
            <p class="font-bold text-slate-900">Giáo viên</p>
            <p class="mt-1 text-xs text-slate-600">Tạo lớp, soạn bài tập, đề thi &amp; lưu trữ Drive.</p>
          </button>
          <button
            type="button"
            class="rounded-2xl border p-4 text-left transition"
            :class="role === 'STUDENT' ? 'border-blue-600 bg-blue-50' : 'border-slate-200 bg-white'"
            @click="role = 'STUDENT'"
          >
            <p class="font-bold text-slate-900">Học sinh</p>
            <p class="mt-1 text-xs text-slate-600">Tham gia lớp học, làm bài thi &amp; theo dõi kết quả.</p>
          </button>
        </div>

        <button
          type="submit"
          :disabled="saving"
          class="min-h-[44px] w-full rounded-xl bg-blue-600 px-4 text-sm font-semibold text-white hover:bg-blue-700"
        >
          {{ saving ? 'Đang khởi tạo...' : 'Bắt đầu sử dụng EasyConnect' }}
        </button>
      </form>
    </div>
  </div>
</template>

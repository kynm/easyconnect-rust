<script setup lang="ts">
import { ref } from 'vue'
import { useRouter } from 'vue-router'
import AppShell from '../components/AppShell.vue'
import { apiRequest } from '../services/api'

const router = useRouter()
const classCode = ref('')
const statusMessage = ref<string | null>(null)
const error = ref<string | null>(null)
const submitting = ref(false)

async function onJoin() {
  error.value = null
  statusMessage.value = null
  submitting.value = true
  try {
    const res = await apiRequest<{
      class_public_id: string
      class_name: string
      membership_status: string
    }>('/api/v1/classes/join', {
      method: 'POST',
      body: JSON.stringify({ class_code: classCode.value.trim().toUpperCase() })
    })
    if (res.membership_status === 'ACTIVE') {
      await router.push(`/student/classes/${res.class_public_id}`)
    } else {
      statusMessage.value = `Đã gửi yêu cầu tham gia lớp "${res.class_name}". Vui lòng chờ giáo viên duyệt.`
    }
  } catch (e: unknown) {
    error.value = e instanceof Error ? e.message : 'Không thể tham gia lớp học.'
  } finally {
    submitting.value = false
  }
}
</script>

<template>
  <AppShell section="student">
    <div class="mx-auto max-w-md py-6">
      <div class="w-full rounded-2xl border border-slate-200 bg-white p-6 shadow-sm sm:p-8">
      <h1 class="text-xl font-bold text-slate-900">Tham gia lớp học</h1>
      <p class="mt-1 text-sm text-slate-500">Nhập mã lớp 6 ký tự do giáo viên cung cấp</p>

      <div v-if="error" class="mt-4 rounded-xl border border-red-200 bg-red-50 p-3 text-sm text-red-700">
        {{ error }}
      </div>
      <div
        v-if="statusMessage"
        class="mt-4 rounded-xl border border-emerald-200 bg-emerald-50 p-3 text-sm text-emerald-800"
      >
        {{ statusMessage }}
      </div>

      <form class="mt-5 space-y-4" @submit.prevent="onJoin">
        <input
          v-model="classCode"
          type="text"
          maxlength="10"
          required
          placeholder="VD: AB12CD"
          class="min-h-[48px] w-full rounded-xl border border-slate-300 px-4 text-center font-mono text-lg font-bold uppercase tracking-widest"
        />
        <button
          type="submit"
          :disabled="submitting"
          class="min-h-[44px] w-full rounded-xl bg-blue-600 px-4 text-sm font-semibold text-white hover:bg-blue-700 disabled:opacity-60"
        >
          {{ submitting ? 'Đang kiểm tra...' : 'Tham gia ngay' }}
        </button>
      </form>
      </div>
    </div>
  </AppShell>
</template>

<script setup lang="ts">
import { ref } from 'vue'
import { useRouter } from 'vue-router'
import AppShell from '../components/AppShell.vue'
import { WORKSPACE_ICONS } from '../data/workspaceIcons'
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
    <div class="mx-auto max-w-md px-2 py-4 sm:px-0 sm:py-8">
      <section class="space-y-5 rounded-2xl border border-slate-200 bg-white p-5 text-center shadow-xl sm:space-y-6 sm:rounded-3xl sm:p-8" aria-labelledby="join-class-heading">
        <div class="mx-auto grid h-14 w-14 place-items-center rounded-2xl bg-emerald-50 text-emerald-700 shadow-inner sm:h-16 sm:w-16">
          <svg aria-hidden="true" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" class="h-7 w-7 sm:h-8 sm:w-8"><path :d="WORKSPACE_ICONS.classes" /></svg>
        </div>
        <div>
          <h1 id="join-class-heading" class="text-xl font-bold text-slate-900 sm:text-2xl">Tham gia lớp học</h1>
          <p class="mt-1 text-xs leading-relaxed text-slate-600">Nhập mã lớp (6 ký tự) do thầy cô cung cấp để gửi yêu cầu vào lớp.</p>
        </div>
        <p v-if="error" role="alert" class="rounded-xl border border-red-200 bg-red-50 p-3 text-sm text-red-700">{{ error }}</p>
        <p v-if="statusMessage" role="status" class="rounded-xl border border-emerald-200 bg-emerald-50 p-3 text-sm text-emerald-800">{{ statusMessage }}</p>
        <form class="space-y-4" @submit.prevent="onJoin">
          <label for="class-code" class="sr-only">Mã lớp</label>
          <input id="class-code" v-model="classCode" type="text" maxlength="10" required autocomplete="off"
            autocapitalize="characters" spellcheck="false" placeholder="Ví dụ: ENG10A"
            class="min-h-[52px] w-full rounded-xl border-2 border-slate-300 px-4 py-3 text-center font-mono text-xl font-extrabold uppercase tracking-widest focus:border-emerald-500 focus:ring-4 focus:ring-emerald-500/20 sm:rounded-2xl sm:text-2xl" />
          <button type="submit" :disabled="submitting" class="min-h-[48px] w-full rounded-xl bg-emerald-600 px-4 py-3.5 text-sm font-bold text-white shadow-md hover:bg-emerald-700 disabled:opacity-60">
            {{ submitting ? 'Đang kiểm tra…' : 'Tham gia lớp →' }}
          </button>
        </form>
        <div class="space-y-1.5 border-t border-slate-100 pt-4 text-left text-xs leading-relaxed text-slate-600">
          <p class="font-semibold">Lưu ý cho học sinh</p>
          <ul class="list-disc space-y-1.5 pl-4">
            <li>Nếu lớp học yêu cầu phê duyệt, em sẽ ở trạng thái Chờ duyệt cho đến khi thầy cô chấp nhận.</li>
            <li>Kiểm tra kỹ mã lớp trước khi gửi yêu cầu.</li>
          </ul>
        </div>
      </section>
    </div>
  </AppShell>
</template>

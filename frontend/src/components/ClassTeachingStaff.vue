<script setup lang="ts">
import { ref } from 'vue'
import { apiRequest } from '../services/api'

type Role = 'TEACHER' | 'ASSISTANT'
interface Member { user_public_id: string; name: string; role: string }
const props = defineProps<{ endpoint: string; members: Member[] }>()
const emit = defineEmits<{ changed: [] }>()
const email = ref('')
const role = ref<Role>('TEACHER')
const confirm = ref<HTMLDialogElement>()
const pending = ref<{ member: Member; transfer: boolean }>()
const busy = ref(false)
const status = ref('')
const error = ref('')
const field = 'min-h-[44px] w-full rounded-xl border border-slate-300 px-3 text-sm'
const button = 'min-h-[44px] rounded-xl border border-slate-300 px-3 text-sm font-semibold disabled:opacity-50'

async function mutate(path: string, method: 'POST' | 'PATCH' | 'DELETE', body?: object) {
  if (busy.value) return
  busy.value = true
  error.value = ''
  status.value = ''
  try {
    await apiRequest(`${props.endpoint}/teaching-staff${path}`, { method, body: body ? JSON.stringify(body) : undefined })
    if (!path) email.value = ''
    status.value = 'Đã cập nhật nhân sự lớp.'
    confirm.value?.close()
    emit('changed')
  } catch (cause) {
    error.value = cause instanceof Error ? cause.message : 'Không thể cập nhật nhân sự lớp.'
  } finally {
    busy.value = false
  }
}

function ask(member: Member, transfer: boolean) {
  pending.value = { member, transfer }
  error.value = ''
  confirm.value?.showModal()
}

function applyConfirmed() {
  const change = pending.value
  if (!change) return
  const path = `/${encodeURIComponent(change.member.user_public_id)}`
  if (change.transfer) void mutate(`${path}/primary`, 'POST')
  else void mutate(path, 'DELETE')
}

function changeRole(member: Member, event: Event) {
  const select = event.target as HTMLSelectElement
  const next = select.value as Role
  select.value = member.role
  if (next !== member.role) void mutate(`/${encodeURIComponent(member.user_public_id)}`, 'PATCH', { role: next })
}
</script>

<template>
  <section class="space-y-3 rounded-2xl border border-slate-200 bg-white p-4 shadow-sm sm:p-5">
    <h2 class="font-bold text-slate-900">Nhân sự giảng dạy</h2>
    <form class="flex flex-wrap items-end gap-2" @submit.prevent="mutate('', 'POST', { email, role })">
      <label class="grid min-w-0 flex-1 gap-1 text-sm">Email giáo viên
        <input v-model.trim="email" type="email" autocomplete="off" maxlength="191" required :class="field">
      </label>
      <label class="grid gap-1 text-sm">Vai trò
        <select v-model="role" :class="field">
          <option value="TEACHER">Đồng giáo viên</option><option value="ASSISTANT">Trợ giảng</option>
        </select>
      </label>
      <button type="submit" :class="[button, 'bg-blue-700 text-white']" :disabled="busy">Thêm giáo viên</button>
    </form>
    <p v-if="status" role="status" class="text-sm text-emerald-800">{{ status }}</p>
    <p v-if="error && !confirm?.open" role="alert" class="text-sm text-red-700">{{ error }}</p>
    <ul v-if="members.length" class="divide-y divide-slate-200">
      <li v-for="member in members" :key="member.user_public_id" class="flex flex-wrap items-center justify-between gap-2 py-2">
        <strong class="min-w-0 break-words text-sm">{{ member.name }}</strong>
        <span v-if="member.role === 'OWNER'" class="text-sm text-slate-600">Phụ trách chính</span>
        <div v-else class="flex flex-wrap gap-2">
          <select :value="member.role" :aria-label="`Vai trò của ${member.name}`" :class="[field, 'w-auto']" :disabled="busy" @change="changeRole(member, $event)">
            <option value="TEACHER">Đồng giáo viên</option><option value="ASSISTANT">Trợ giảng</option>
          </select>
          <button type="button" :class="button" :disabled="busy" @click="ask(member, true)">Chuyển phụ trách chính</button>
          <button type="button" :class="[button, 'text-red-700']" :disabled="busy" @click="ask(member, false)">Gỡ khỏi lớp</button>
        </div>
      </li>
    </ul>
    <dialog ref="confirm" aria-labelledby="class-staff-confirm" class="m-auto w-[calc(100%-2rem)] max-w-md space-y-3 rounded-2xl bg-white p-4 shadow-xl backdrop:bg-slate-900/50" @cancel="busy && $event.preventDefault()">
      <h3 id="class-staff-confirm" class="font-bold">{{ pending?.transfer ? 'Chuyển phụ trách chính' : 'Gỡ giáo viên khỏi lớp' }}</h3>
      <p v-if="pending?.transfer" class="text-sm">{{ pending.member.name }} sẽ phụ trách chính và bạn sẽ là đồng giáo viên.</p>
      <p v-else class="text-sm">{{ pending?.member.name }} sẽ mất quyền quản lý lớp này.</p>
      <p v-if="error" role="alert" class="text-sm text-red-700">{{ error }}</p>
      <div class="flex flex-wrap gap-2">
        <button type="button" :class="button" :disabled="busy" @click="applyConfirmed">Xác nhận</button>
        <button type="button" :class="button" :disabled="busy" @click="confirm?.close()">Hủy</button>
      </div>
    </dialog>
  </section>
</template>

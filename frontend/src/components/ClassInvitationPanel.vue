<script setup lang="ts">
import { computed, onMounted, ref, watch } from 'vue'
import { apiRequest } from '../services/api'

interface Invitation {
  public_id: string
  token: string | null
  approval_mode: string
  is_active: number
  max_members: number | null
  expires_at: string | null
}

const props = defineProps<{ endpoint: string; joinPolicy: string }>()
const invitation = ref<Invitation>()
const loading = ref(true)
const saving = ref(false)
const error = ref('')
const notice = ref('')
const qr = ref('')
const rotateDialog = ref<HTMLDialogElement>()
const restoring = ref('')
const form = ref({ approval_mode: 'REQUIRE_APPROVAL', active: true, max_members: '' as string | number, expires_at: '' })
const url = computed(() => invitation.value?.token ? new URL(`/j/${encodeURIComponent(invitation.value.token)}`, window.location.origin).href : '')
const expired = computed(() => invitation.value?.expires_at && Date.parse(invitation.value.expires_at) < Date.now())
const label = computed(() => invitation.value?.is_active ? expired.value ? 'Hết hạn' : 'Đang hoạt động' : 'Đã tắt')
const input = 'block min-h-[44px] w-full rounded-lg border border-slate-300 px-3 text-sm'
const button = 'min-h-[44px] rounded-lg border border-slate-200 px-3 text-sm font-semibold disabled:opacity-60'

function present(invite?: Invitation) {
  invitation.value = invite
  let expiresAt = ''
  if (invite?.expires_at) {
    const date = new Date(invite.expires_at)
    date.setMinutes(date.getMinutes() - date.getTimezoneOffset())
    expiresAt = date.toISOString().slice(0, 16)
  }
  form.value = {
    approval_mode: ['AUTO', 'AUTO_APPROVE'].includes(invite?.approval_mode ?? props.joinPolicy) ? 'AUTO_APPROVE' : 'REQUIRE_APPROVAL',
    active: invite ? Boolean(invite.is_active) : true,
    max_members: invite?.max_members ?? '',
    expires_at: expiresAt,
  }
}

watch(url, async (link, _, onCleanup) => {
  qr.value = ''
  if (!link) return
  let obsolete = false
  onCleanup(() => { obsolete = true })
  try {
    const { toDataURL } = await import('qrcode')
    const png = await toDataURL(link, { width: 192, margin: 4 })
    if (!obsolete) qr.value = png
  } catch {
    if (!obsolete) error.value = 'Không thể tạo mã QR. Có thể sao chép liên kết.'
  }
})

async function load() {
  loading.value = true
  error.value = ''
  try {
    const result = await apiRequest<{ invitation: Invitation | null }>(`${props.endpoint}/invite`, { cache: 'no-store' })
    present(result.invitation ?? undefined)
  } catch (cause) {
    error.value = cause instanceof Error ? cause.message : 'Không thể tải liên kết mời.'
  } finally {
    loading.value = false
  }
}

onMounted(load)

async function mutate(action: () => Promise<Invitation>, success: string) {
  if (saving.value) return
  saving.value = true
  error.value = ''
  notice.value = ''
  try {
    present(await action())
    notice.value = success
  } catch (cause) {
    error.value = cause instanceof Error ? cause.message : 'Không thể lưu liên kết mời.'
  } finally {
    saving.value = false
  }
}

function generate() {
  rotateDialog.value?.close()
  return mutate(() => apiRequest<Invitation>(`${props.endpoint}/invite/regenerate`, {
    method: 'POST', body: JSON.stringify({ approval_mode: form.value.approval_mode }),
  }), 'Đã tạo liên kết mời mới.')
}

function save() {
  return mutate(() => apiRequest<Invitation>(`${props.endpoint}/invite`, {
    method: 'PATCH',
    body: JSON.stringify({
      public_id: invitation.value?.public_id,
      approval_mode: form.value.approval_mode,
      is_active: form.value.active,
      max_members: form.value.max_members === '' ? null : Number(form.value.max_members),
      expires_at: form.value.expires_at ? new Date(form.value.expires_at).toISOString() : null,
    }),
  }), 'Đã lưu cấu hình liên kết mời.')
}

function restore() {
  return mutate(async () => {
    const path = new URL(restoring.value.trim()).pathname
    const token = path.match(/^\/j\/([a-f0-9]{32}|[a-f0-9]{64})$/)?.[1]
    if (!token) throw new Error('Nhập đầy đủ địa chỉ liên kết tham gia đã phát hành.')
    return apiRequest<Invitation>(`${props.endpoint}/invite/restore`, {
      method: 'POST', body: JSON.stringify({ token }),
    })
  }, 'Đã khôi phục liên kết mời.')
}

async function copy() {
  try {
    await navigator.clipboard.writeText(url.value)
    notice.value = 'Đã sao chép liên kết mời.'
  } catch {
    notice.value = 'Chọn liên kết để sao chép thủ công.'
  }
}
</script>

<template>
  <div class="space-y-4 rounded-2xl border border-slate-200 bg-white p-4 shadow-sm sm:p-5">
    <div class="flex flex-wrap items-center justify-between gap-2">
      <h2 class="font-bold text-slate-900">Liên kết mời lớp học</h2>
      <span v-if="invitation" class="rounded-lg bg-slate-100 px-2 py-1 text-xs font-semibold text-slate-700">{{ label }}</span>
    </div>
    <p v-if="loading" role="status" class="text-sm text-slate-600">Đang tải liên kết…</p>
    <p v-if="notice" role="status" class="text-sm text-emerald-800">{{ notice }}</p>
    <p v-if="error" role="alert" class="text-sm text-red-700">{{ error }}</p>
    <div v-if="url" class="flex flex-wrap items-center gap-4">
      <img v-if="qr" :src="qr" width="192" height="192" alt="Mã QR của liên kết mời lớp" class="max-w-full rounded-lg border">
      <div class="min-w-0 flex-1 space-y-2">
        <p class="break-all text-sm text-slate-700">{{ url }}</p>
        <div class="flex flex-wrap gap-2">
          <button type="button" :class="button" @click="copy">Sao chép liên kết</button>
          <a v-if="qr" :href="qr" download="ma-qr-lop-hoc.png" :class="[button, 'inline-flex items-center']">Tải mã QR</a>
        </div>
      </div>
    </div>
    <form v-else-if="invitation" class="flex flex-wrap items-end gap-2" @submit.prevent="restore">
      <label class="min-w-0 flex-1 text-sm">Liên kết đã phát hành
        <input v-model="restoring" required type="url" maxlength="2048" :class="input">
      </label>
      <button type="submit" :class="button" :disabled="saving">Khôi phục liên kết</button>
    </form>
    <form v-if="invitation" class="grid gap-3 sm:grid-cols-2" @submit.prevent="save">
      <label class="text-sm">Chế độ duyệt liên kết mời
        <select v-model="form.approval_mode" :class="input">
          <option value="REQUIRE_APPROVAL">Giáo viên duyệt</option>
          <option value="AUTO_APPROVE">Tự động duyệt</option>
        </select>
      </label>
      <label class="text-sm">Hết hạn lúc <input v-model="form.expires_at" type="datetime-local" :class="input"></label>
      <label class="text-sm">Số thành viên tối đa <input v-model="form.max_members" type="number" min="1" max="1000" :class="input"></label>
      <label class="flex min-h-[44px] items-center gap-2 text-sm"><input v-model="form.active" type="checkbox"> Bật liên kết tham gia</label>
      <div class="flex flex-wrap gap-2 sm:col-span-2">
        <button :disabled="saving" class="min-h-[44px] rounded-lg bg-blue-700 px-3 text-sm font-semibold text-white">Lưu cấu hình</button>
        <button :class="button" :disabled="saving" type="button" @click="rotateDialog?.showModal()">Tạo liên kết mới</button>
      </div>
    </form>
    <button v-else-if="!loading && !error" type="button" :class="button" :disabled="saving" @click="generate">Tạo liên kết mời</button>
    <button v-else-if="!loading" type="button" :class="button" @click="load">Thử lại</button>
    <dialog ref="rotateDialog" aria-labelledby="rotate-invitation-title" class="m-auto w-[calc(100%-2rem)] max-w-sm rounded-xl bg-white p-5 shadow-xl backdrop:bg-slate-900/50">
      <h3 id="rotate-invitation-title" class="font-bold">Tạo liên kết mời mới?</h3>
      <p class="my-3 text-sm text-slate-700">Liên kết đã chia sẻ sẽ hết hiệu lực.</p>
      <div class="flex flex-wrap justify-end gap-2">
        <button type="button" :class="button" autofocus @click="rotateDialog?.close()">Hủy</button>
        <button type="button" class="min-h-[44px] rounded-lg bg-blue-700 px-3 text-sm font-semibold text-white" @click="generate">Xác nhận tạo</button>
      </div>
    </dialog>
  </div>
</template>

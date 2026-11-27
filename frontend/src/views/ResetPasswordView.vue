<script setup lang="ts">
import { ref } from 'vue'
import { useRoute } from 'vue-router'
import { apiRequest } from '../services/api'

const route = useRoute()
const fragment = new URLSearchParams(route.hash.slice(1))
const email = ref(fragment.get('email') ?? (typeof route.query.email === 'string' ? route.query.email : ''))
const token = fragment.get('token') ?? String(route.params.token || '')
const password = ref('')
const confirmation = ref('')
const error = ref('')
const submitting = ref(false)
const completed = ref(false)

async function submit() {
  error.value = ''
  if (password.value !== confirmation.value) {
    error.value = 'Mật khẩu xác nhận không khớp.'
    return
  }
  submitting.value = true
  try {
    await apiRequest('/api/v1/auth/reset-password', {
      method: 'POST',
      body: JSON.stringify({
        email: email.value,
        token,
        new_password: password.value
      })
    })
    completed.value = true
    password.value = ''
    confirmation.value = ''
  } catch (e: unknown) {
    error.value = e instanceof Error ? e.message : 'Không thể đặt lại mật khẩu.'
  } finally {
    submitting.value = false
  }
}
</script>

<template>
  <main class="ec-public-copy mx-auto max-w-md space-y-4 px-4 py-8 text-slate-700">
    <h1 class="text-2xl font-bold">Đặt lại mật khẩu</h1>
    <p v-if="error" role="alert" class="rounded-xl border border-red-200 bg-red-50 p-3 text-sm text-red-700">{{ error }}</p>
    <template v-if="completed">
      <p role="status" class="rounded-xl border border-emerald-200 bg-emerald-50 p-3 text-sm text-emerald-800">Đã đặt lại mật khẩu.</p>
      <RouterLink to="/login" replace class="text-blue-600 hover:underline">Quay lại đăng nhập</RouterLink>
    </template>
    <form v-else @submit.prevent="submit">
      <label for="reset-email">Email</label>
      <input id="reset-email" v-model="email" type="email" required autocomplete="email" class="mt-1 block min-h-[44px] w-full rounded-xl border border-slate-300 px-3 py-2" />
      <label for="reset-password">Mật khẩu mới</label>
      <input id="reset-password" v-model="password" type="password" required minlength="8" maxlength="128" autocomplete="new-password" class="mt-1 block min-h-[44px] w-full rounded-xl border border-slate-300 px-3 py-2" />
      <label for="reset-confirmation">Xác nhận mật khẩu</label>
      <input id="reset-confirmation" v-model="confirmation" type="password" required minlength="8" maxlength="128" autocomplete="new-password" class="mt-1 block min-h-[44px] w-full rounded-xl border border-slate-300 px-3 py-2" />
      <button type="submit" :disabled="submitting" class="mt-3 min-h-[44px] rounded-xl bg-blue-600 px-4 py-2 text-white hover:bg-blue-700 disabled:opacity-60">
        {{ submitting ? 'Đang đặt lại…' : 'Đặt lại mật khẩu' }}
      </button>
    </form>
  </main>
</template>

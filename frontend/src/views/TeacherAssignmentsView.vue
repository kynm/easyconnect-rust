<script setup lang="ts">
import { onMounted, ref } from 'vue'
import AppShell from '../components/AppShell.vue'
import { apiRequest } from '../services/api'

const assignments = ref<any[]>([])
const form = ref({ title: '', topic: '', max_score: '10.00', description: '', submission_type: 'BOTH' })
const error = ref<string | null>(null)

async function load() {
  assignments.value = await apiRequest<any[]>('/api/v1/assignments').catch(() => [])
}

onMounted(load)

async function createAssignment() {
  error.value = null
  try {
    await apiRequest('/api/v1/assignments', { method: 'POST', body: JSON.stringify(form.value) })
    form.value = { title: '', topic: '', max_score: '10.00', description: '', submission_type: 'BOTH' }
    await load()
  } catch (e: unknown) {
    error.value = e instanceof Error ? e.message : 'Lỗi tạo bài tập.'
  }
}

async function removeAssignment(pub: string) {
  await apiRequest(`/api/v1/assignments/${encodeURIComponent(pub)}`, { method: 'DELETE' })
  await load()
}
</script>

<template>
  <AppShell section="teacher">
    <div class="space-y-6">
      <h1 class="text-2xl font-extrabold text-slate-900">Quản lý Bài tập giáo viên</h1>
      <div v-if="error" class="rounded-xl border border-red-200 bg-red-50 p-3 text-sm text-red-700">{{ error }}</div>

      <form class="grid grid-cols-1 gap-3 rounded-2xl border border-slate-200 bg-white p-5 sm:grid-cols-2" @submit.prevent="createAssignment">
        <input v-model="form.title" type="text" required placeholder="Tiêu đề bài tập..." class="min-h-[44px] rounded-xl border border-slate-300 px-3 text-sm" />
        <input v-model="form.topic" type="text" placeholder="Chuyên đề..." class="min-h-[44px] rounded-xl border border-slate-300 px-3 text-sm" />
        <input v-model="form.max_score" type="text" placeholder="Điểm tối đa (VD: 10.00)" class="min-h-[44px] rounded-xl border border-slate-300 px-3 text-sm" />
        <select v-model="form.submission_type" class="min-h-[44px] rounded-xl border border-slate-300 px-3 text-sm">
          <option value="BOTH">Văn bản &amp; Tệp đính kèm</option>
          <option value="TEXT">Chỉ văn bản</option>
          <option value="FILE">Chỉ tệp đính kèm</option>
        </select>
        <textarea v-model="form.description" rows="2" placeholder="Hướng dẫn làm bài..." class="sm:col-span-2 rounded-xl border border-slate-300 p-3 text-sm" />
        <div class="sm:col-span-2 flex justify-end">
          <button type="submit" class="min-h-[44px] rounded-xl bg-blue-600 px-5 text-sm font-semibold text-white">+ Tạo bài tập</button>
        </div>
      </form>

      <div class="grid grid-cols-1 gap-4 md:grid-cols-2">
        <article v-for="a in assignments" :key="a.public_id" class="flex items-start justify-between gap-3 rounded-2xl border border-slate-200 bg-white p-5 shadow-sm">
          <div>
            <h2 class="font-bold text-slate-900">{{ a.title }}</h2>
            <p class="mt-1 text-xs text-slate-500">Điểm tối đa: {{ a.max_score }} · {{ a.submission_type }}</p>
            <p v-if="a.description" class="mt-2 text-xs text-slate-600">{{ a.description }}</p>
          </div>
          <button type="button" class="text-xs font-semibold text-red-600 hover:underline" @click="removeAssignment(a.public_id)">Xóa</button>
        </article>
      </div>
    </div>
  </AppShell>
</template>

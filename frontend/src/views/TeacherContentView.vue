<script setup lang="ts">
import { onMounted, ref } from 'vue'
import AppShell from '../components/AppShell.vue'
import { apiRequest, apiUpload, type ClassItem } from '../services/api'

const lessons = ref<any[]>([])
const resources = ref<any[]>([])
const files = ref<any[]>([])
const classes = ref<ClassItem[]>([])
const tab = ref<'lessons' | 'resources' | 'files'>('lessons')

const lessonForm = ref({ title: '', topic: '', description: '' })
const resourceForm = ref({ title: '', topic: '', teacher_file_public_id: '' })
const publishTarget = ref({ class_public_id: '', kind: 'lesson', item_public_id: '' })
const msg = ref<string | null>(null)
const err = ref<string | null>(null)

async function loadAll() {
  const [l, r, f, c] = await Promise.all([
    apiRequest<any[]>('/api/v1/lessons').catch(() => []),
    apiRequest<any[]>('/api/v1/resources').catch(() => []),
    apiRequest<any[]>('/api/v1/files').catch(() => []),
    apiRequest<ClassItem[]>('/api/v1/classes').catch(() => [])
  ])
  lessons.value = l
  resources.value = r
  files.value = f
  classes.value = c
}

onMounted(loadAll)

async function createLesson() {
  msg.value = null
  err.value = null
  try {
    await apiRequest('/api/v1/lessons', { method: 'POST', body: JSON.stringify(lessonForm.value) })
    lessonForm.value = { title: '', topic: '', description: '' }
    msg.value = 'Đã tạo bài giảng mới.'
    await loadAll()
  } catch (e: unknown) {
    err.value = e instanceof Error ? e.message : 'Lỗi tạo bài giảng.'
  }
}

async function createResource() {
  msg.value = null
  err.value = null
  try {
    await apiRequest('/api/v1/resources', {
      method: 'POST',
      body: JSON.stringify({
        title: resourceForm.value.title,
        topic: resourceForm.value.topic || null,
        teacher_file_public_id: resourceForm.value.teacher_file_public_id || null
      })
    })
    resourceForm.value = { title: '', topic: '', teacher_file_public_id: '' }
    msg.value = 'Đã tạo tài liệu.'
    await loadAll()
  } catch (e: unknown) {
    err.value = e instanceof Error ? e.message : 'Lỗi tạo tài liệu.'
  }
}

async function uploadFile(e: Event) {
  const input = e.target as HTMLInputElement
  const f = input.files?.[0]
  if (!f) return
  msg.value = null
  err.value = null
  try {
    const fd = new FormData()
    fd.append('file', f)
    await apiUpload('/api/v1/files/upload', fd)
    msg.value = 'Đã tải tệp lên kho lưu trữ thành công.'
    await loadAll()
  } catch (error: unknown) {
    err.value = error instanceof Error ? error.message : 'Tải tệp thất bại.'
  }
}

async function publishToClass() {
  if (!publishTarget.value.class_public_id || !publishTarget.value.item_public_id) return
  const segment = publishTarget.value.kind === 'lesson' ? 'lessons' : 'resources'
  await apiRequest(
    `/api/v1/classes/${encodeURIComponent(publishTarget.value.class_public_id)}/${segment}/${encodeURIComponent(publishTarget.value.item_public_id)}/publish`,
    { method: 'POST', body: '{}' }
  )
  msg.value = 'Đã xuất bản nội dung vào lớp học!'
}
</script>

<template>
  <AppShell section="teacher">
    <div class="space-y-6">
      <div>
        <h1 class="text-2xl font-extrabold text-slate-900">Kho Nội dung, Bài giảng &amp; Tệp</h1>
        <p class="text-sm text-slate-600">Quản lý bài giảng, tài liệu đính kèm và tệp đã tải lên (hỗ trợ phát Range 206).</p>
      </div>

      <div v-if="msg" class="rounded-xl border border-emerald-200 bg-emerald-50 p-3 text-sm text-emerald-800">{{ msg }}</div>
      <div v-if="err" class="rounded-xl border border-red-200 bg-red-50 p-3 text-sm text-red-700">{{ err }}</div>

      <div class="flex gap-2 overflow-x-auto">
        <button type="button" class="min-h-[44px] rounded-xl px-4 text-sm font-semibold" :class="tab === 'lessons' ? 'bg-blue-600 text-white' : 'border border-slate-200 bg-white'" @click="tab = 'lessons'">
          Bài giảng ({{ lessons.length }})
        </button>
        <button type="button" class="min-h-[44px] rounded-xl px-4 text-sm font-semibold" :class="tab === 'resources' ? 'bg-blue-600 text-white' : 'border border-slate-200 bg-white'" @click="tab = 'resources'">
          Tài liệu ({{ resources.length }})
        </button>
        <button type="button" class="min-h-[44px] rounded-xl px-4 text-sm font-semibold" :class="tab === 'files' ? 'bg-blue-600 text-white' : 'border border-slate-200 bg-white'" @click="tab = 'files'">
          Kho tệp ({{ files.length }})
        </button>
      </div>

      <!-- Lessons -->
      <section v-if="tab === 'lessons'" class="space-y-4">
        <form class="grid grid-cols-1 gap-3 rounded-2xl border border-slate-200 bg-white p-5 sm:grid-cols-3" @submit.prevent="createLesson">
          <input v-model="lessonForm.title" type="text" required placeholder="Tên bài giảng..." class="min-h-[44px] rounded-xl border border-slate-300 px-3 text-sm" />
          <input v-model="lessonForm.topic" type="text" placeholder="Chủ đề..." class="min-h-[44px] rounded-xl border border-slate-300 px-3 text-sm" />
          <button type="submit" class="min-h-[44px] rounded-xl bg-blue-600 px-4 text-sm font-semibold text-white">+ Thêm bài giảng</button>
        </form>
        <div class="grid grid-cols-1 gap-3 md:grid-cols-2">
          <div v-for="l in lessons" :key="l.public_id" class="flex items-center justify-between rounded-2xl border border-slate-200 bg-white p-4">
            <div>
              <p class="font-bold text-slate-900">{{ l.title }}</p>
              <p class="text-xs text-slate-500">{{ l.topic || l.lesson_type }}</p>
            </div>
            <div class="flex items-center gap-2">
              <select v-model="publishTarget.class_public_id" class="min-h-[36px] rounded-lg border border-slate-200 px-2 text-xs">
                <option value="">Chọn lớp...</option>
                <option v-for="c in classes" :key="c.public_id" :value="c.public_id">{{ c.name }}</option>
              </select>
              <button type="button" class="rounded-lg bg-blue-50 px-3 py-1.5 text-xs font-semibold text-blue-700" @click="publishTarget.kind = 'lesson'; publishTarget.item_public_id = l.public_id; publishToClass()">
                Xuất bản
              </button>
            </div>
          </div>
        </div>
      </section>

      <!-- Resources -->
      <section v-else-if="tab === 'resources'" class="space-y-4">
        <form class="grid grid-cols-1 gap-3 rounded-2xl border border-slate-200 bg-white p-5 sm:grid-cols-3" @submit.prevent="createResource">
          <input v-model="resourceForm.title" type="text" required placeholder="Tên tài liệu..." class="min-h-[44px] rounded-xl border border-slate-300 px-3 text-sm" />
          <select v-model="resourceForm.teacher_file_public_id" class="min-h-[44px] rounded-xl border border-slate-300 px-3 text-sm">
            <option value="">Không gắn tệp</option>
            <option v-for="f in files" :key="f.public_id" :value="f.public_id">{{ f.original_name }}</option>
          </select>
          <button type="submit" class="min-h-[44px] rounded-xl bg-blue-600 px-4 text-sm font-semibold text-white">+ Tạo tài liệu</button>
        </form>
        <div v-for="r in resources" :key="r.public_id" class="flex flex-wrap items-center justify-between gap-2 rounded-2xl border border-slate-200 bg-white p-4">
          <div>
            <p class="font-bold text-slate-900">{{ r.title }}</p>
            <p class="text-xs text-slate-500">{{ r.file_name }}</p>
          </div>
          <div class="flex items-center gap-2">
            <select v-model="publishTarget.class_public_id" class="min-h-[36px] rounded-lg border border-slate-200 px-2 text-xs">
              <option value="">Chọn lớp...</option>
              <option v-for="c in classes" :key="c.public_id" :value="c.public_id">{{ c.name }}</option>
            </select>
            <button type="button" class="rounded-lg bg-blue-50 px-3 py-1.5 text-xs font-semibold text-blue-700" @click="publishTarget.kind = 'resource'; publishTarget.item_public_id = r.public_id; publishToClass()">
              Xuất bản
            </button>
          </div>
        </div>
      </section>

      <!-- Files -->
      <section v-else class="space-y-4">
        <div class="rounded-2xl border border-dashed border-blue-300 bg-white p-6">
          <label class="block text-sm font-bold text-slate-900" for="file-up">Tải lên tệp bài giảng / PDF / Ảnh (≤ 50MB)</label>
          <input id="file-up" type="file" class="mt-2 text-xs" @change="uploadFile" />
        </div>
        <div v-for="f in files" :key="f.public_id" class="flex items-center justify-between rounded-2xl border border-slate-200 bg-white p-4">
          <div>
            <p class="font-bold text-slate-900">{{ f.original_name }}</p>
            <p class="text-xs text-slate-500">{{ f.mime_type }} · {{ Math.round(f.file_size / 1024) }} KB · {{ f.storage_target }}</p>
          </div>
          <a :href="`/api/v1/files/${f.public_id}/download`" class="rounded-xl bg-slate-100 px-3 py-2 text-xs font-semibold text-slate-800 hover:bg-slate-200">Tải về</a>
        </div>
      </section>
    </div>
  </AppShell>
</template>

<script setup lang="ts">
import { ref, watch } from 'vue'
import { apiRequest } from '../services/api'
import { uploadTeacherFiles, type TeacherUpload } from '../services/teacherUploads'

interface PromptFile { index: number; name: string }

export interface ClassHomework {
  public_id: string
  assignment_public_id: string
  class_name: string
  title: string
  description: string | null
  prompt_files: PromptFile[]
  topic: string | null
  max_score: string
  submission_type: string
  open_at: string | null
  due_at: string | null
  allow_late: boolean
  allow_resubmit: boolean
  assigned_student_ids: string[]
  assignment_scope: 'all' | 'selected'
  status: string
  can_manage: boolean
  target_count: number
  submitted_count: number
  graded_count: number
  late_count: number
}

interface StudentHomework {
  public_id: string
  title: string
  description: string | null
  prompt_files: PromptFile[]
  due_at: string | null
  assignment_type: string
  submission_status: string | null
}

const props = defineProps<{ classId: string; teacher: boolean; visible: boolean; students: { user_public_id: string; name: string }[] }>()
const emit = defineEmits<{ count: [value: number] }>()
const homework = ref<(ClassHomework | StudentHomework)[]>([])
const loading = ref(true)
const error = ref('')
const dialog = ref<HTMLDialogElement>()
const removal = ref<HTMLDialogElement>()
const current = ref<ClassHomework>()
const draft = ref<ClassHomework>()
const saving = ref(false)
const actionError = ref('')
const notice = ref('')
const uploads = ref<TeacherUpload[]>([])
const replaceFiles = ref(false)
const studentSearch = ref('')
const filteredStudents = (list: { user_public_id: string; name: string }[]) => {
  const q = studentSearch.value.trim().toLocaleLowerCase('vi')
  return q ? list.filter(s => s.name.toLocaleLowerCase('vi').includes(q)) : list
}
const isOverdue = (dueAt: string | null) => Boolean(dueAt && Date.parse(dueAt) < Date.now())
const dates = new Intl.DateTimeFormat('vi-VN', { dateStyle: 'short', timeStyle: 'short' })
const field = 'min-h-[44px] w-full rounded-xl border border-slate-300 px-3 py-2 text-sm'
const button = 'min-h-[44px] rounded-xl border border-slate-300 px-3 text-sm font-semibold disabled:opacity-50'
const modes: Record<string, string> = { TEXT: 'Soạn văn bản', FILE: 'Nộp tệp', BOTH: 'Văn bản hoặc tệp' }
const aliases: Record<string, string> = { ONLINE_TEXT: 'TEXT', FILE_UPLOAD: 'FILE', ALL: 'BOTH' }

async function load() {
  loading.value = true
  error.value = ''
  try {
    const classId = encodeURIComponent(props.classId)
    homework.value = props.teacher
      ? await apiRequest<ClassHomework[]>(`/api/v1/classes/${classId}/assignments`)
      : (await apiRequest<StudentHomework[]>(`/api/v1/learning/assignments?class_public_id=${classId}`))
          .filter(item => item.assignment_type === 'HOMEWORK')
    emit('count', homework.value.length)
  } catch (cause) {
    error.value = cause instanceof Error ? cause.message : 'Không thể tải bài tập của lớp.'
  } finally {
    loading.value = false
  }
}

watch(() => [props.classId, props.teacher], load, { immediate: true })
watch(() => props.visible, visible => { if (visible && !loading.value) void load() })

function status(item: StudentHomework) {
  if (item.submission_status === 'GRADED') return 'Đã chấm'
  if (item.submission_status === 'LATE') return 'Nộp muộn'
  if (item.submission_status) return 'Đã nộp'
  return item.due_at && new Date(item.due_at).getTime() < Date.now() ? 'Chưa nộp · Đã quá hạn' : 'Chưa nộp'
}

function inputDate(value: string | null) {
  if (!value) return ''
  const date = new Date(value)
  date.setMinutes(date.getMinutes() - date.getTimezoneOffset())
  return date.toISOString().slice(0, 16)
}

function openEditor(item: ClassHomework) {
  uploads.value = []
  replaceFiles.value = false
  current.value = item
  draft.value = {
    ...item, assigned_student_ids: [...item.assigned_student_ids],
    open_at: inputDate(item.open_at), due_at: inputDate(item.due_at),
    submission_type: aliases[item.submission_type] ?? item.submission_type,
  }
  notice.value = ''
  actionError.value = ''
  dialog.value?.showModal()
}

function confirmRemoval(item: ClassHomework) {
  current.value = item
  notice.value = ''
  actionError.value = ''
  removal.value?.showModal()
}

async function changePublication(method: 'PATCH' | 'DELETE') {
  if (!current.value || saving.value) return
  saving.value = true
  actionError.value = ''
  try {
    const fields = draft.value
    const file_public_ids = method === 'PATCH' ? await uploadTeacherFiles(uploads.value, 'ASSIGNMENT') : []
    await apiRequest(`/api/v1/classes/${encodeURIComponent(props.classId)}/assignments/${encodeURIComponent(current.value.public_id)}`, {
      method,
      body: method === 'PATCH' && fields ? JSON.stringify({
        title: fields.title,
        description: fields.description,
        topic: fields.topic,
        max_score: String(fields.max_score),
        submission_type: fields.submission_type,
        open_at: fields.open_at ? new Date(fields.open_at).toISOString() : null,
        due_at: fields.due_at ? new Date(fields.due_at).toISOString() : null,
        allow_late: fields.allow_late,
        allow_resubmit: fields.allow_resubmit,
        assignment_scope: fields.assignment_scope,
        student_public_ids: fields.assigned_student_ids,
        file_public_ids,
        replace_prompt_files: replaceFiles.value,
      }) : undefined,
    })
    notice.value = method === 'PATCH' ? 'Đã cập nhật bài tập.' : 'Đã gỡ bài tập khỏi lớp.'
    dialog.value?.close()
    removal.value?.close()
    await load()
  } catch (cause) {
    actionError.value = cause instanceof Error ? cause.message : 'Không thể cập nhật bài tập.'
  } finally {
    saving.value = false
  }
}
</script>

<template>
  <section class="space-y-4 rounded-2xl border border-slate-200 bg-white p-4 shadow-sm sm:p-5" :aria-busy="loading">
    <header class="flex flex-wrap items-center justify-between gap-2">
      <h2 class="font-bold text-slate-900">Bài tập đã giao</h2>
      <RouterLink v-if="teacher" :to="{ path: '/teacher/assignments', query: { class: classId } }" class="inline-flex min-h-[44px] items-center rounded-xl bg-blue-50 px-3 text-sm font-semibold text-blue-700">Kho bài tập</RouterLink>
    </header>
    <p v-if="notice" role="status" class="text-sm text-emerald-800">{{ notice }}</p>
    <p v-if="loading" role="status" class="text-sm text-slate-600">Đang tải bài tập…</p>
    <div v-else-if="error" role="alert" class="text-sm text-red-700">{{ error }}
      <button type="button" class="min-h-[44px] px-2 font-semibold underline" @click="load">Thử lại</button>
    </div>
    <p v-else-if="!homework.length" class="text-sm text-slate-600">Chưa có bài tập được giao.</p>
    <ul v-else class="divide-y divide-slate-200">
      <li v-for="item in homework" :key="item.public_id" class="space-y-2 py-4">
        <div class="flex flex-wrap items-center gap-2">
          <h3 class="break-words font-semibold text-slate-900">{{ item.title }}</h3>
          <template v-if="'target_count' in item">
            <span v-if="item.topic" class="rounded-full bg-slate-100 px-2 py-0.5 text-xs font-medium text-slate-700">{{ item.topic }}</span>
            <span class="rounded-full bg-blue-50 px-2 py-0.5 text-xs font-medium text-blue-700">{{ modes[aliases[item.submission_type] ?? item.submission_type] ?? item.submission_type }}</span>
            <span class="rounded-full bg-indigo-50 px-2 py-0.5 text-xs font-medium text-indigo-700">Thang {{ Number(item.max_score) }}đ</span>
            <span class="rounded-full bg-slate-100 px-2 py-0.5 text-xs font-medium text-slate-700">{{ item.assignment_scope === 'selected' ? `👥 ${item.target_count} học sinh` : 'Cả lớp' }}</span>
            <span v-if="item.allow_resubmit" class="rounded-full bg-emerald-50 px-2 py-0.5 text-xs font-medium text-emerald-700">Cho phép nộp lại</span>
          </template>
        </div>
        <p class="text-sm" :class="isOverdue(item.due_at) ? 'font-semibold text-red-700' : 'text-slate-600'">
          Hạn nộp {{ item.due_at ? dates.format(new Date(item.due_at)) : 'không giới hạn' }}
          <span v-if="isOverdue(item.due_at)"> · Đã quá hạn</span>
        </p>
        <p v-if="item.description" class="whitespace-pre-wrap break-words text-sm text-slate-700">{{ item.description }}</p>
        <ul v-if="item.prompt_files.length" aria-label="Tệp đề bài" class="space-y-1 text-sm">
          <li v-for="file in item.prompt_files" :key="file.index">
            <a :href="`/api/v1/assignment-publications/${item.public_id}/files/${file.index}`" class="inline-flex min-h-[44px] items-center break-all font-semibold text-blue-700">{{ file.name }}</a>
          </li>
        </ul>
        <template v-if="'target_count' in item">
          <div class="flex flex-wrap gap-x-4 gap-y-1 text-sm text-slate-700">
            <span>Đã nộp {{ item.submitted_count }}/{{ item.target_count }}</span>
            <span>Đã chấm {{ item.graded_count }}</span>
            <span v-if="item.late_count">Nộp muộn {{ item.late_count }}</span>
            <span>Chưa nộp {{ Math.max(0, item.target_count - item.submitted_count) }}</span>
          </div>
          <div class="flex flex-wrap items-center gap-x-4 gap-y-1">
            <RouterLink :to="{ path: '/teacher/assignments', query: { class: classId, publication: item.public_id } }" class="inline-flex min-h-[44px] items-center font-semibold text-blue-700">Xem bài nộp</RouterLink>
            <button v-if="item.can_manage" type="button" :class="button" @click="openEditor(item)">Sửa bài tập</button>
            <button v-if="item.can_manage" type="button" :class="[button, 'text-red-700']" @click="confirmRemoval(item)">Gỡ bài tập</button>
          </div>
        </template>
        <template v-else>
          <p class="text-sm text-slate-700">{{ status(item) }}</p>
          <RouterLink :to="{ path: '/student/assignments', query: { class: classId, publication: item.public_id } }" class="inline-flex min-h-[44px] items-center font-semibold text-blue-700">Mở bài tập</RouterLink>
        </template>
      </li>
    </ul>
    <dialog ref="dialog" aria-labelledby="homework-edit-title" class="m-auto max-h-[90vh] w-[calc(100%-2rem)] max-w-xl overflow-y-auto rounded-2xl bg-white p-4 shadow-xl backdrop:bg-slate-900/50" @cancel="saving && $event.preventDefault()">
      <form v-if="draft" class="grid gap-3 sm:grid-cols-2" @submit.prevent="changePublication('PATCH')">
        <h3 id="homework-edit-title" class="font-bold sm:col-span-2">Sửa bài tập</h3>
        <label class="grid gap-1 text-sm sm:col-span-2">Tiêu đề <input v-model="draft.title" required minlength="3" maxlength="255" :class="field"></label>
        <label class="grid gap-1 text-sm sm:col-span-2">Nội dung và hướng dẫn <textarea v-model="draft.description" rows="4" maxlength="10000" :class="field" /></label>
        <fieldset class="space-y-2 rounded-xl border border-slate-200 p-3 sm:col-span-2">
          <legend class="px-1 text-sm font-semibold">Tệp đề bài</legend>
          <ul v-if="draft.prompt_files.length && !replaceFiles" class="text-sm text-slate-700">
            <li v-for="file in draft.prompt_files" :key="file.index" class="break-all">{{ file.name }}</li>
          </ul>
          <label v-if="draft.prompt_files.length" class="flex min-h-[44px] items-center gap-2 text-sm">
            <input v-model="replaceFiles" type="checkbox" :disabled="saving"> Gỡ tệp hiện tại khi lưu
          </label>
          <label class="grid gap-1 text-sm">Thêm tệp đề bài
            <input type="file" multiple :disabled="saving" :class="field" @change="uploads = Array.from(($event.target as HTMLInputElement).files ?? [], file => ({ file }))">
          </label>
        </fieldset>
        <label class="grid gap-1 text-sm">Chủ đề <input v-model="draft.topic" maxlength="255" :class="field"></label>
        <label class="grid gap-1 text-sm">Thang điểm <input v-model="draft.max_score" type="number" required min="1" max="100" step="0.01" :class="field"></label>
        <label class="grid gap-1 text-sm sm:col-span-2">Hình thức nộp
          <select v-model="draft.submission_type" :class="field">
            <option v-for="(label, mode) in modes" :key="mode" :value="mode">{{ label }}</option>
          </select>
        </label>
        <label class="grid gap-1 text-sm">Mở nộp <input v-model="draft.open_at" type="datetime-local" :class="field"></label>
        <label class="grid gap-1 text-sm">Hạn nộp <input v-model="draft.due_at" type="datetime-local" :class="field"></label>
        <label class="flex min-h-[44px] items-center gap-2 text-sm"><input v-model="draft.allow_late" type="checkbox"> Cho phép nộp muộn</label>
        <label class="flex min-h-[44px] items-center gap-2 text-sm"><input v-model="draft.allow_resubmit" type="checkbox"> Cho phép nộp lại</label>
        <label class="grid gap-1 text-sm sm:col-span-2">Đối tượng nhận
          <select v-model="draft.assignment_scope" :class="field">
            <option value="all">Cả lớp</option>
            <option value="selected">Chọn học sinh</option>
          </select>
        </label>
        <fieldset v-if="draft.assignment_scope === 'selected'" class="space-y-2 rounded-xl border p-3 sm:col-span-2">
          <legend class="px-1 text-sm font-semibold">Học sinh được giao ({{ draft.assigned_student_ids.length }}/{{ students.length }})</legend>
          <div class="flex flex-wrap items-center gap-2">
            <input v-model="studentSearch" type="search" placeholder="Tìm học sinh..." class="min-h-[40px] flex-1 rounded-lg border px-2.5 text-sm" />
            <button type="button" class="min-h-[40px] rounded-lg border px-2.5 text-xs font-semibold" @click="draft.assigned_student_ids = students.map(s => s.user_public_id)">Chọn tất cả</button>
            <button type="button" class="min-h-[40px] rounded-lg border px-2.5 text-xs font-semibold" @click="draft.assigned_student_ids = []">Bỏ chọn</button>
          </div>
          <div class="max-h-36 overflow-y-auto">
            <label v-for="student in filteredStudents(students)" :key="student.user_public_id" class="flex min-h-[44px] items-center gap-2 text-sm">
              <input v-model="draft.assigned_student_ids" :value="student.user_public_id" type="checkbox"> {{ student.name }}
            </label>
          </div>
        </fieldset>
        <p v-if="actionError" role="alert" class="text-sm text-red-700 sm:col-span-2">{{ actionError }}</p>
        <div class="flex flex-wrap gap-2 sm:col-span-2">
          <button type="submit" :class="[button, 'bg-blue-700 text-white']" :disabled="saving">Lưu bài tập</button>
          <button type="button" :class="button" :disabled="saving" @click="dialog?.close()">Hủy</button>
        </div>
      </form>
    </dialog>
    <dialog ref="removal" aria-labelledby="homework-remove-title" class="m-auto w-[calc(100%-2rem)] max-w-md space-y-3 rounded-2xl bg-white p-4 shadow-xl backdrop:bg-slate-900/50" @cancel="saving && $event.preventDefault()">
      <h3 id="homework-remove-title" class="font-bold">Gỡ bài tập khỏi lớp</h3>
      <p class="text-sm">Gỡ bài tập “{{ current?.title }}” sẽ xóa bài nộp và điểm của lượt giao này.</p>
      <p v-if="actionError" role="alert" class="text-sm text-red-700">{{ actionError }}</p>
      <div class="flex flex-wrap gap-2">
        <button type="button" :class="[button, 'bg-red-700 text-white']" :disabled="saving" @click="changePublication('DELETE')">Xác nhận gỡ bài tập</button>
        <button type="button" :class="button" :disabled="saving" @click="removal?.close()">Hủy</button>
      </div>
    </dialog>
  </section>
</template>

<script setup lang="ts">
import { computed, onMounted, ref } from 'vue'
import { apiRequest } from '../services/api'
import ClassRoadmapMatrix from './ClassRoadmapMatrix.vue'
import RoadmapLinkEditor, { type LinkDraft, type LinkKind, type LinkOption } from './RoadmapLinkEditor.vue'

export interface RoadmapPhase {
  public_id: string
  title: string
  expected_completion_date: string | null
  is_completed: boolean
  note: string | null
}
interface Item {
  public_id: string
  phase_public_id: string
  title: string
  description: string | null
  expected_completion_date: string | null
  is_active: boolean
  my_status: string | null
  my_score: string | null
  my_feedback: string | null
  link_kind: LinkKind | null
  link_public_id: string | null
  link_url: string | null
  assigned_count?: number
  achieved_count?: number
  good_count?: number
  needs_practice_count?: number
  not_assessed_count?: number
}
interface EvalLog {
  status: string
  score: string | null
  feedback: string | null
  evaluated_by_name: string | null
  evaluated_at: string | null
  change_reason: string | null
}
interface Student {
  public_id: string
  name: string
  status: string | null
  score: string | null
  feedback: string | null
  is_published: boolean
}
const props = defineProps<{
  endpoint: string
  phases: RoadmapPhase[]
  staff: boolean
  roster: { user_public_id: string; name: string; role: string; status: string }[]
}>()
const emit = defineEmits<{ phasesChanged: [phases: RoadmapPhase[]]; openSection: [section: 'lessons' | 'resources' | 'assignments' | 'quizzes'] }>()
const url = computed(() => `${props.endpoint}/roadmap`)
const items = ref<Item[]>([])
const progress = ref<{ assigned_count: number; achieved_count: number; progress_percent: number }>()
const roster = ref<Student[]>([])
const opened = ref('')
const editing = ref('')
const batchOpen = ref(false)
const batch = ref({ students: [] as string[], status: 'ACHIEVED', score: '', feedback: '', overwrite: false })
const historyDialog = ref<HTMLDialogElement>()
const historyTitle = ref('')
const historyLogs = ref<EvalLog[]>([])
const historyBusy = ref(false)
const todayStr = new Intl.DateTimeFormat('sv-SE', { timeZone: 'Asia/Ho_Chi_Minh' }).format(new Date())
const completedPhaseCount = computed(() => props.phases.filter(p => p.is_completed).length)
const classProgressPercent = computed(() => props.phases.length ? Math.round((completedPhaseCount.value / props.phases.length) * 100) : 0)
const currentPhase = computed(() => props.phases.find(p => !p.is_completed))
const overduePhaseCount = computed(() => props.phases.filter(p => !p.is_completed && p.expected_completion_date && p.expected_completion_date < todayStr).length)

async function openHistory(subItemId: string, student: Student) {
  historyTitle.value = student.name
  historyLogs.value = []
  historyBusy.value = true
  historyDialog.value?.showModal()
  try {
    historyLogs.value = await apiRequest<EvalLog[]>(`${url.value}/sub-items/${encodeURIComponent(subItemId)}/history/${encodeURIComponent(student.public_id)}`, { cache: 'no-store' })
  } catch {
    historyLogs.value = []
  } finally {
    historyBusy.value = false
  }
}
const phaseTitle = ref('')
const editingPhase = ref('')
const phaseDraft = ref({ title: '', expected_completion_date: '', note: '' })
const newItem = ref({ phase: '', title: '', description: '', date: '', everyone: true, students: [] as string[] })
const editingItem = ref('')
const itemDraft = ref({ title: '', description: '', date: '', active: true, syncRoster: false, students: [] as string[] })
const emptyLink = (): LinkDraft => ({ kind: 'NONE', public_id: '', url: '' })
const newLink = ref(emptyLink())
const editLink = ref(emptyLink())
const linkOptions = ref<LinkOption[]>([])
const linksLoading = ref(false)
const linksError = ref('')
const collapsed = ref(new Set<string>())
const drag = ref<{ kind: 'phase' | 'item'; id: string; phase?: string }>()
const confirmation = ref<HTMLDialogElement>()
const deletion = ref<{ kind: 'phase' | 'item'; public_id: string; title: string }>()
const linkSections = {
  LESSON: { tab: 'lessons', label: 'Xem bài giảng trong lớp' },
  RESOURCE: { tab: 'resources', label: 'Xem tài liệu học tập' },
  ASSIGNMENT: { tab: 'assignments', label: 'Xem bài tập trong lớp' },
  QUIZ: { tab: 'quizzes', label: 'Xem đề kiểm tra' },
} as const
const evaluation = ref({ status: 'NOT_ASSESSED', score: '', feedback: '', published: true })
const busy = ref(false)
const error = ref('')
const message = ref('')
const statusLabels: Record<string, string> = {
  NOT_ASSESSED: 'Chưa đánh giá',
  NEEDS_PRACTICE: 'Cần luyện thêm',
  ACHIEVED: 'Đạt',
  EXCELLENT: 'Xuất sắc',
  EXEMPTED: 'Được miễn',
}
const input = 'w-full min-h-[44px] rounded-lg border border-slate-300 px-3 py-2 text-sm'
const button = 'min-h-[44px] rounded-lg border border-slate-300 px-3 text-sm font-semibold disabled:opacity-50'

async function run(action: () => Promise<void>) {
  if (busy.value) return
  busy.value = true
  error.value = ''
  message.value = ''
  try {
    await action()
  } catch (cause: unknown) {
    error.value = cause instanceof Error ? cause.message : 'Không thể tải lộ trình.'
  } finally {
    busy.value = false
  }
}

function loadItems() {
  return apiRequest<Item[]>(`${url.value}/sub-items`).then(rows => { items.value = rows })
}

onMounted(() => run(async () => {
  await Promise.all([
    loadItems(),
    props.staff ? Promise.resolve() : apiRequest<typeof progress.value>(`${url.value}/my-progress`).then(data => { progress.value = data }),
  ])
}))

function createPhase() {
  return run(async () => {
    const phase = await apiRequest<RoadmapPhase>(url.value, { method: 'POST', body: JSON.stringify({ title: phaseTitle.value }) })
    emit('phasesChanged', [...props.phases, phase])
    phaseTitle.value = ''
    message.value = 'Đã thêm giai đoạn.'
  })
}

function startPhaseEdit(phase: RoadmapPhase) {
  editingPhase.value = phase.public_id
  phaseDraft.value = {
    title: phase.title,
    expected_completion_date: phase.expected_completion_date ?? '',
    note: phase.note ?? '',
  }
}

function replacePhase(updated: RoadmapPhase) {
  emit('phasesChanged', props.phases.map(phase => phase.public_id === updated.public_id ? updated : phase))
}

function editPhase() {
  return run(async () => {
    const fields = phaseDraft.value
    const phase = await apiRequest<RoadmapPhase>(`${url.value}/${editingPhase.value}`, {
      method: 'PATCH',
      body: JSON.stringify({ ...fields, expected_completion_date: fields.expected_completion_date || null }),
    })
    replacePhase(phase)
    editingPhase.value = ''
    message.value = 'Đã sửa giai đoạn.'
  })
}

function markPhase(phase: RoadmapPhase) {
  return run(async () => {
    const updated = await apiRequest<RoadmapPhase>(`${url.value}/${phase.public_id}/completion`, {
      method: 'PATCH',
      body: JSON.stringify({ is_completed: !phase.is_completed }),
    })
    replacePhase(updated)
    message.value = updated.is_completed ? 'Đã đánh dấu hoàn thành.' : 'Đã bỏ đánh dấu hoàn thành.'
  })
}

function movePhase(phase: RoadmapPhase, offset: -1 | 1) {
  return reorderPhase(phase, props.phases.findIndex(row => row.public_id === phase.public_id) + offset)
}

function reorderPhase(phase: RoadmapPhase, target: number) {
  return run(async () => {
    const phases = [...props.phases]
    const index = phases.findIndex(row => row.public_id === phase.public_id)
    if (index < 0 || index === target || !phases[target]) return
    phases.splice(index, 1)
    phases.splice(target, 0, phase)
    const ordered = await apiRequest<RoadmapPhase[]>(`${url.value}/reorder`, {
      method: 'PATCH',
      body: JSON.stringify({ items: phases.map((row, position) => ({ public_id: row.public_id, sort_order: position + 1 })) }),
    })
    emit('phasesChanged', ordered)
    message.value = 'Đã cập nhật thứ tự lộ trình.'
  })
}

async function loadLinkOptions() {
  if (linksLoading.value) return
  linksLoading.value = true
  linksError.value = ''
  try {
    linkOptions.value = await apiRequest<LinkOption[]>(`${url.value}/link-options`, { cache: 'no-store' })
  } catch (cause) {
    linksError.value = cause instanceof Error ? cause.message : 'Không thể tải nội dung liên kết.'
  } finally {
    linksLoading.value = false
  }
}

function startItem(phase: string) {
  newItem.value = { phase, title: '', description: '', date: '', everyone: true, students: [] }
  newLink.value = emptyLink()
  if (phase) void loadLinkOptions()
}

function saveItem() {
  return run(async () => {
    const draft = newItem.value
    const item = await apiRequest<Item>(`${url.value}/phases/${draft.phase}/sub-items`, {
      method: 'POST',
      body: JSON.stringify({
        title: draft.title,
        description: draft.description,
        expected_completion_date: draft.date || null,
        student_public_ids: draft.everyone ? null : draft.students,
        link: newLink.value,
      }),
    })
    items.value.push(item)
    startItem('')
    message.value = 'Đã thêm và giao mục học.'
  })
}

function phaseItems(phase: string) {
  return items.value.filter(row => row.phase_public_id === phase)
}

function editItem(item: Item) {
  editLink.value = {
    kind: item.link_url || item.link_public_id ? item.link_kind ?? 'NONE' : 'NONE',
    url: item.link_url ?? '', public_id: item.link_public_id ?? '',
  }
  void loadLinkOptions()
  return run(async () => {
    const assigned = await apiRequest<Student[]>(`${url.value}/sub-items/${item.public_id}/students`)
    itemDraft.value = {
      title: item.title,
      description: item.description ?? '',
      date: item.expected_completion_date ?? '',
      active: item.is_active,
      syncRoster: false,
      students: assigned.map(student => student.public_id),
    }
    editingItem.value = item.public_id
  })
}

function updateItem(item: Item) {
  return run(async () => {
    const draft = itemDraft.value
    await apiRequest(`${url.value}/sub-items/${item.public_id}`, {
      method: 'PATCH',
      body: JSON.stringify({
        title: draft.title,
        description: draft.description,
        expected_completion_date: draft.date || null,
        link: editLink.value,
        is_active: draft.active,
        student_public_ids: draft.syncRoster ? draft.students : undefined,
      }),
    })
    await loadItems()
    if (opened.value === item.public_id) {
      if (!draft.active) opened.value = ''
      else await loadRoster(item.public_id)
    }
    editingItem.value = ''
    message.value = 'Đã sửa mục học.'
  })
}

function duplicateItem(item: Item) {
  return run(async () => {
    await apiRequest(`${url.value}/sub-items/${item.public_id}/duplicate`, { method: 'POST' })
    await loadItems()
    message.value = 'Đã nhân bản mục học.'
  })
}

function moveItem(item: Item, offset: -1 | 1) {
  const index = phaseItems(item.phase_public_id).findIndex(current => current.public_id === item.public_id)
  return reorderItem(item, index + offset)
}

function reorderItem(item: Item, target: number) {
  return run(async () => {
    const ordered = phaseItems(item.phase_public_id)
    const index = ordered.findIndex(current => current.public_id === item.public_id)
    if (index < 0 || index === target || !ordered[target]) return
    ordered.splice(index, 1)
    ordered.splice(target, 0, item)
    await apiRequest(`${url.value}/phases/${item.phase_public_id}/sub-items/reorder`, {
      method: 'PATCH',
      body: JSON.stringify({ public_ids: ordered.map(current => current.public_id) }),
    })
    await loadItems()
    message.value = 'Đã cập nhật thứ tự mục học.'
  })
}

function startDrag(event: DragEvent, kind: 'phase' | 'item', id: string, phase?: string) {
  if (busy.value || !props.staff || !event.dataTransfer) return
  drag.value = { kind, id, phase }
  event.dataTransfer.effectAllowed = 'move'
  event.dataTransfer.setData('text/plain', id)
}

function allowDrop(event: DragEvent, kind: 'phase' | 'item', phase?: string) {
  if (drag.value?.kind === kind && drag.value.phase === phase) event.preventDefault()
}

function drop(event: DragEvent, kind: 'phase' | 'item', target: number, phase?: string) {
  const source = drag.value
  if (source?.kind !== kind || source.phase !== phase) return
  event.preventDefault()
  event.stopPropagation()
  drag.value = undefined
  if (kind === 'phase') {
    const phase = props.phases.find(row => row.public_id === source.id)
    if (phase) void reorderPhase(phase, target)
  } else {
    const item = items.value.find(row => row.public_id === source.id)
    if (item) void reorderItem(item, target)
  }
}

function togglePhase(id: string) {
  if (collapsed.value.has(id)) collapsed.value.delete(id)
  else collapsed.value.add(id)
}

function askRemoval(kind: 'phase' | 'item', row: { public_id: string; title: string }) {
  deletion.value = { kind, public_id: row.public_id, title: row.title }
  confirmation.value?.showModal()
}

function remove() {
  return run(async () => {
    const selected = deletion.value
    if (!selected) return
    const nested = selected.kind === 'phase' ? '' : '/sub-items'
    try {
      await apiRequest(`${url.value}${nested}/${encodeURIComponent(selected.public_id)}`, { method: 'DELETE' })
    } finally {
      confirmation.value?.close()
    }
    if (selected.kind === 'phase') {
      emit('phasesChanged', props.phases.filter(row => row.public_id !== selected.public_id))
      items.value = items.value.filter(row => row.phase_public_id !== selected.public_id)
      message.value = 'Đã xóa giai đoạn.'
    } else {
      items.value = items.value.filter(row => row.public_id !== selected.public_id)
      message.value = 'Đã xóa mục học.'
    }
  })
}

function linkSection(kind: LinkKind | null) {
  return kind && kind !== 'URL' && kind !== 'NONE' ? linkSections[kind] : undefined
}

function followLink(kind: LinkKind | null) {
  const destination = linkSection(kind)
  if (destination) emit('openSection', destination.tab)
}

async function loadRoster(id: string) {
  roster.value = await apiRequest<Student[]>(`${url.value}/sub-items/${id}/students`)
}

function openRoster(id: string) {
  batchOpen.value = false
  if (opened.value === id) {
    opened.value = ''
    return
  }
  return run(async () => {
    await loadRoster(id)
    opened.value = id
    editing.value = ''
  })
}

function startBatch() {
  batch.value = { students: [], status: 'ACHIEVED', score: '', feedback: '', overwrite: false }
  batchOpen.value = true
}

function saveBatch(id: string) {
  return run(async () => {
    const draft = batch.value
    const result = await apiRequest<{ evaluated_count: number }>(`${url.value}/sub-items/${id}/evaluate-batch`, {
      method: 'POST',
      body: JSON.stringify({
        overwrite_custom: draft.overwrite,
        evaluations: draft.students.map(student_public_id => ({
          student_public_id, status: draft.status, score: draft.score === '' ? null : String(draft.score), feedback: draft.feedback || null,
        })),
      }),
    })
    batchOpen.value = false
    await loadRoster(id)
    message.value = `Đã công bố đánh giá cho ${result.evaluated_count} học sinh.`
  })
}

function edit(student: Student) {
  editing.value = student.public_id
  evaluation.value = {
    status: student.status === 'COMPLETED' ? 'ACHIEVED' : student.status ?? 'NOT_ASSESSED',
    score: student.score ?? '',
    feedback: student.feedback ?? '',
    published: student.status ? student.is_published : true,
  }
}

function saveEvaluation(id: string) {
  return run(async () => {
    const fields = evaluation.value
    await apiRequest(`${url.value}/sub-items/${id}/evaluate`, {
      method: 'POST',
      body: JSON.stringify({
        student_public_id: editing.value,
        status: fields.status,
        score: fields.score === '' ? null : fields.score,
        feedback: fields.feedback.trim() || null,
        overwrite_custom: true,
        is_published: fields.published,
      }),
    })
    await loadRoster(id)
    editing.value = ''
    message.value = fields.published ? 'Đã công bố đánh giá.' : 'Đã lưu đánh giá nháp.'
  })
}
</script>

<template>
  <section class="space-y-3">
    <p v-if="error" role="alert" class="rounded-lg bg-red-50 p-3 text-sm text-red-800">{{ error }}</p>
    <p v-if="message" role="status" class="rounded-lg bg-emerald-50 p-3 text-sm text-emerald-800">{{ message }}</p>
    <form v-if="staff" class="grid items-end gap-2 rounded-xl border bg-white p-4 sm:grid-cols-[minmax(0,1fr)_auto]" @submit.prevent="createPhase">
      <label class="text-sm font-semibold">Tên giai đoạn
        <input id="roadmap-phase-title" v-model="phaseTitle" :class="input" type="text" required minlength="2" maxlength="255" />
      </label>
      <button :class="button" :disabled="busy">Thêm giai đoạn</button>
    </form>

    <div v-if="staff && phases.length" class="space-y-2 rounded-2xl border border-slate-200 bg-white p-4 shadow-sm">
      <div class="flex flex-wrap items-center justify-between gap-2 text-sm">
        <div>
          <strong class="text-slate-900">Tiến độ lộ trình lớp: {{ classProgressPercent }}%</strong>
          <span class="ml-2 text-xs text-slate-600">({{ completedPhaseCount }}/{{ phases.length }} giai đoạn hoàn thành)</span>
        </div>
        <div class="flex flex-wrap items-center gap-2">
          <span v-if="overduePhaseCount" class="rounded-full bg-red-100 px-2.5 py-0.5 text-xs font-semibold text-red-700">⚠️ {{ overduePhaseCount }} giai đoạn quá hạn</span>
          <span v-else-if="completedPhaseCount === phases.length" class="rounded-full bg-emerald-100 px-2.5 py-0.5 text-xs font-semibold text-emerald-800">🎉 Đã hoàn thành toàn bộ lộ trình</span>
        </div>
      </div>
      <progress class="w-full" max="100" :value="classProgressPercent" aria-label="Tiến độ lộ trình lớp">{{ classProgressPercent }}%</progress>
      <p v-if="currentPhase" class="text-xs text-blue-700">
        Đang học: <strong>{{ currentPhase.title }}</strong>
        <span v-if="currentPhase.expected_completion_date"> · Dự kiến {{ currentPhase.expected_completion_date.split('-').reverse().join('/') }}</span>
      </p>
    </div>

    <div v-if="progress" class="rounded-xl border bg-white p-4 text-sm">
      <p>Tiến độ của bạn · {{ progress.achieved_count }}/{{ progress.assigned_count }} mục đạt yêu cầu</p>
      <progress class="mt-2 w-full" max="100" :value="progress.progress_percent" aria-label="Tiến độ lộ trình">{{ progress.progress_percent }}%</progress>
    </div>
    <p v-if="!phases.length" class="rounded-xl border bg-white p-4 text-sm text-slate-600">Chưa có lộ trình học tập.</p>
    <article v-for="(phase, index) in phases" :key="phase.public_id" class="space-y-3 rounded-xl border bg-white p-4"
      @dragover="allowDrop($event, 'phase')" @drop="drop($event, 'phase', index)">
      <header class="flex flex-wrap items-center justify-between gap-2">
        <div>
          <h3 class="font-bold">{{ phase.title }}</h3>
          <p v-if="phase.note" class="text-sm text-slate-600">{{ phase.note }}</p>
          <p v-if="phase.expected_completion_date" class="text-sm text-slate-600">
            Hạn dự kiến <time :datetime="phase.expected_completion_date">{{ phase.expected_completion_date.split('-').reverse().join('/') }}</time>
          </p>
        </div>
        <span class="rounded bg-slate-100 px-2 py-1 text-xs">{{ phase.is_completed ? 'Hoàn thành' : 'Đang học' }}</span>
        <div class="flex flex-wrap gap-2">
          <button type="button" :class="button" :aria-expanded="!collapsed.has(phase.public_id)" @click="togglePhase(phase.public_id)">{{ collapsed.has(phase.public_id) ? 'Mở rộng' : 'Thu gọn' }}</button>
          <button v-if="staff" type="button" :class="button" :disabled="busy" @click="collapsed.delete(phase.public_id); startItem(phase.public_id)">Thêm mục học</button>
        </div>
      </header>
      <div v-if="staff" class="flex flex-wrap gap-2">
        <ClassRoadmapMatrix :endpoint="url" :phase="phase.public_id" :labels="statusLabels" />
        <button type="button" :class="button" :disabled="busy" @click="startPhaseEdit(phase)">Sửa giai đoạn</button>
        <button type="button" :class="button" :disabled="busy" @click="markPhase(phase)">{{ phase.is_completed ? 'Bỏ đánh dấu hoàn thành' : 'Đánh dấu hoàn thành' }}</button>
        <button type="button" :class="button" :disabled="busy || index === 0" @click="movePhase(phase, -1)">Chuyển lên</button>
        <button type="button" :class="button" :disabled="busy || index === phases.length - 1" @click="movePhase(phase, 1)">Chuyển xuống</button>
        <button type="button" :class="[button, 'text-red-700']" :disabled="busy" @click="askRemoval('phase', phase)">Xóa giai đoạn</button>
        <span v-if="phases.length > 1" draggable="true" class="hidden min-h-[44px] cursor-grab items-center px-2 font-semibold text-slate-600 sm:inline-flex"
          @dragstart="startDrag($event, 'phase', phase.public_id)" @dragend="drag = undefined">Kéo giai đoạn</span>
      </div>
      <form v-if="staff && editingPhase === phase.public_id" class="grid gap-2 rounded-lg border p-3 sm:grid-cols-2" @submit.prevent="editPhase">
        <label class="block text-sm">Nội dung học
          <input v-model="phaseDraft.title" :class="input" type="text" required minlength="2" maxlength="255" />
        </label>
        <label class="block text-sm">Ngày dự kiến hoàn thành
          <input v-model="phaseDraft.expected_completion_date" :class="input" type="date" />
        </label>
        <label class="block text-sm sm:col-span-2">Ghi chú
          <textarea v-model="phaseDraft.note" :class="input" maxlength="1000" />
        </label>
        <div class="flex flex-wrap gap-2 sm:col-span-2">
          <button :class="button" :disabled="busy">Lưu giai đoạn</button>
          <button type="button" :class="button" :disabled="busy" @click="editingPhase = ''">Hủy</button>
        </div>
      </form>
      <form v-if="staff && newItem.phase === phase.public_id" class="space-y-2 rounded-lg border p-3" @submit.prevent="saveItem">
        <label class="block text-sm">Tên mục <input id="roadmap-item-title" v-model="newItem.title" :class="input" type="text" required minlength="2" maxlength="255" /></label>
        <label class="block text-sm">Mô tả <textarea v-model="newItem.description" :class="input" maxlength="2000" /></label>
        <label class="block text-sm">Hạn dự kiến <input v-model="newItem.date" :class="input" type="date" /></label>
        <RoadmapLinkEditor v-model="newLink" :options="linkOptions" :loading="linksLoading" :error="linksError" />
        <label class="flex min-h-[44px] items-center gap-2 text-sm"><input v-model="newItem.everyone" type="checkbox" /> Giao cho cả lớp hiện tại</label>
        <fieldset v-if="!newItem.everyone">
          <legend class="text-sm">Học sinh được giao</legend>
          <label v-for="member in props.roster.filter(row => row.role === 'STUDENT' && row.status === 'ACTIVE')" :key="member.user_public_id" class="flex min-h-[44px] items-center gap-2 text-sm">
            <input v-model="newItem.students" type="checkbox" :value="member.user_public_id" /> {{ member.name }}
          </label>
        </fieldset>
        <button :class="button" :disabled="busy || (!newItem.everyone && !newItem.students.length)">Lưu và giao mục</button>
        <button type="button" :class="button" :disabled="busy" class="ml-2" @click="startItem('')">Hủy</button>
      </form>
      <div v-for="(item, index) in (collapsed.has(phase.public_id) ? [] : phaseItems(phase.public_id))" :key="item.public_id"
        class="space-y-2 rounded-lg border p-3 text-sm"
        @dragover="allowDrop($event, 'item', phase.public_id)" @drop="drop($event, 'item', index, phase.public_id)">
        <h4 class="break-words font-semibold">
          {{ item.title }}
          <span v-if="!item.is_active" class="ml-1 rounded bg-slate-100 px-2 py-0.5 text-xs">Đã ẩn</span>
          <span v-if="item.expected_completion_date && item.expected_completion_date < todayStr && !phase.is_completed" class="ml-1 rounded bg-red-100 px-2 py-0.5 text-xs font-semibold text-red-700">Quá hạn</span>
        </h4>
        <div v-if="staff && (item.assigned_count ?? 0) > 0" class="flex flex-wrap gap-1.5 text-xs">
          <span class="rounded-full bg-slate-100 px-2 py-0.5 font-medium text-slate-700">Giao: {{ item.assigned_count }} HS</span>
          <span class="rounded-full bg-emerald-50 px-2 py-0.5 font-medium text-emerald-700">Đạt: {{ item.achieved_count ?? 0 }}</span>
          <span class="rounded-full bg-blue-50 px-2 py-0.5 font-medium text-blue-700">Tốt: {{ item.good_count ?? 0 }}</span>
          <span class="rounded-full bg-amber-50 px-2 py-0.5 font-medium text-amber-800">Cần luyện: {{ item.needs_practice_count ?? 0 }}</span>
          <span class="rounded-full bg-slate-50 px-2 py-0.5 font-medium text-slate-600">Chưa ĐG: {{ item.not_assessed_count ?? 0 }}</span>
          <span class="rounded-full bg-indigo-50 px-2 py-0.5 font-semibold text-indigo-700">Tỷ lệ: {{ Math.round(((item.achieved_count ?? 0) / (item.assigned_count || 1)) * 100) }}%</span>
        </div>
        <p v-if="item.description" class="whitespace-pre-wrap text-slate-700">{{ item.description }}</p>
        <p v-if="item.expected_completion_date">Hạn dự kiến · <time :datetime="item.expected_completion_date">{{ item.expected_completion_date.split('-').reverse().join('/') }}</time></p>
        <a v-if="item.link_kind === 'URL' && item.link_url" :href="item.link_url" target="_blank" rel="noopener noreferrer"
          class="inline-flex min-h-[44px] items-center font-semibold text-blue-700">Mở tài liệu liên kết</a>
        <button v-else-if="linkSection(item.link_kind)" type="button" class="min-h-[44px] font-semibold text-blue-700"
          @click="followLink(item.link_kind)">{{ linkSection(item.link_kind)?.label }}</button>
        <template v-if="staff">
          <div class="flex flex-wrap gap-2">
            <button type="button" :class="button" :disabled="busy" @click="editItem(item)">Sửa mục học</button>
            <button type="button" :class="button" :disabled="busy" @click="duplicateItem(item)">Nhân bản</button>
            <button type="button" :class="[button, 'text-red-700']" :disabled="busy" @click="askRemoval('item', item)">Xóa mục học</button>
            <button type="button" :class="button" :disabled="busy || index === 0" @click="moveItem(item, -1)">Chuyển mục lên</button>
            <button type="button" :class="button" :disabled="busy || index === phaseItems(phase.public_id).length - 1" @click="moveItem(item, 1)">Chuyển mục xuống</button>
            <span v-if="phaseItems(phase.public_id).length > 1" draggable="true" class="hidden min-h-[44px] cursor-grab items-center px-2 font-semibold text-slate-600 sm:inline-flex"
              @dragstart="startDrag($event, 'item', item.public_id, phase.public_id)" @dragend="drag = undefined">Kéo mục học</span>
            <button v-if="item.is_active" type="button" :class="button" :disabled="busy" :aria-expanded="opened === item.public_id" @click="openRoster(item.public_id)">Đánh giá học sinh</button>
          </div>
          <form v-if="editingItem === item.public_id" class="space-y-2 rounded-lg border p-3" @submit.prevent="updateItem(item)">
            <label class="block">Tên mục học <input v-model="itemDraft.title" :class="input" required minlength="2" maxlength="255" /></label>
            <label class="block">Mô tả <textarea v-model="itemDraft.description" :class="input" maxlength="2000" /></label>
            <label class="block">Hạn dự kiến <input v-model="itemDraft.date" :class="input" type="date" /></label>
            <RoadmapLinkEditor v-model="editLink" :options="linkOptions" :loading="linksLoading" :error="linksError" />
            <label class="flex min-h-[44px] items-center gap-2"><input v-model="itemDraft.active" type="checkbox" /> Hiện với học sinh</label>
            <label class="flex min-h-[44px] items-center gap-2"><input v-model="itemDraft.syncRoster" type="checkbox" /> Sửa danh sách học sinh được giao</label>
            <fieldset v-if="itemDraft.syncRoster">
              <legend>Học sinh được giao</legend>
              <label v-for="member in props.roster.filter(row => row.role === 'STUDENT' && row.status === 'ACTIVE')" :key="member.user_public_id" class="flex min-h-[44px] items-center gap-2">
                <input v-model="itemDraft.students" type="checkbox" :value="member.user_public_id" /> {{ member.name }}
              </label>
            </fieldset>
            <div class="flex flex-wrap gap-2">
              <button :class="button" :disabled="busy">Lưu mục học</button>
              <button type="button" :class="button" @click="editingItem = ''">Hủy</button>
            </div>
          </form>
          <div v-if="opened === item.public_id" class="space-y-2">
            <p v-if="!roster.length" class="text-slate-600">Chưa có học sinh đang học được giao mục này.</p>
            <button v-if="roster.length && !batchOpen" type="button" :class="button" :disabled="busy" @click="startBatch">Đánh giá hàng loạt</button>
            <form v-if="batchOpen" class="space-y-2 rounded-lg border p-3" @submit.prevent="saveBatch(item.public_id)">
              <fieldset class="max-h-36 overflow-y-auto">
                <legend class="font-semibold">Học sinh áp dụng ({{ batch.students.length }}/{{ roster.length }})</legend>
                <div class="my-1 flex gap-2">
                  <button type="button" class="rounded border px-2 py-1 text-xs font-semibold" @click="batch.students = roster.map(s => s.public_id)">Chọn tất cả</button>
                  <button type="button" class="rounded border px-2 py-1 text-xs font-semibold" @click="batch.students = []">Bỏ chọn</button>
                </div>
                <label v-for="student in roster" :key="student.public_id" class="flex min-h-[44px] items-center gap-2">
                  <input v-model="batch.students" type="checkbox" :value="student.public_id"> {{ student.name }}
                </label>
              </fieldset>
              <label class="block">Trạng thái đánh giá
                <select v-model="batch.status" :class="input">
                  <option v-for="(label, value) in statusLabels" :key="value" :value="value">{{ label }}</option>
                </select>
              </label>
              <label class="block">Điểm hàng loạt <input v-model="batch.score" :class="input" type="number" min="0" max="100" step="0.01"></label>
              <label class="block">Nhận xét hàng loạt <textarea v-model.trim="batch.feedback" :class="input" maxlength="2000" /></label>
              <label class="flex min-h-[44px] items-center gap-2"><input v-model="batch.overwrite" type="checkbox"> Ghi đè điểm và nhận xét đã có</label>
              <div class="flex flex-wrap gap-2">
                <button type="submit" :class="button" :disabled="busy || !batch.students.length">Công bố đánh giá hàng loạt</button>
                <button type="button" :class="button" :disabled="busy" @click="batchOpen = false">Hủy</button>
              </div>
            </form>
            <div v-for="student in roster" :key="student.public_id" class="border-t py-2">
              <div class="flex flex-wrap items-center justify-between gap-2">
                <p>{{ student.name }} · {{ statusLabels[student.status ?? 'NOT_ASSESSED'] ?? student.status }}
                  <span v-if="student.status && !student.is_published"> · Nháp</span>
                </p>
                <div class="flex flex-wrap gap-2">
                  <button type="button" :class="button" :disabled="busy" @click="openHistory(item.public_id, student)">Lịch sử</button>
                  <button type="button" :class="button" :disabled="busy" @click="edit(student)">Sửa đánh giá</button>
                </div>
              </div>
              <form v-if="editing === student.public_id" class="space-y-2 py-2" @submit.prevent="saveEvaluation(item.public_id)">
                <label class="block">Trạng thái <select v-model="evaluation.status" :class="input">
                  <option v-for="(label, value) in statusLabels" :key="value" :value="value">{{ label }}</option>
                </select></label>
                <label class="block">Điểm <input v-model="evaluation.score" :class="input" type="number" min="0" max="999.99" step="0.01" /></label>
                <label class="block">Nhận xét <textarea v-model="evaluation.feedback" :class="input" maxlength="2000" /></label>
                <label class="flex min-h-[44px] items-center gap-2"><input v-model="evaluation.published" type="checkbox" /> Công bố cho học sinh</label>
                <button :class="button" :disabled="busy">Lưu đánh giá</button>
              </form>
            </div>
          </div>
        </template>
        <template v-else>
          <p>{{ statusLabels[item.my_status ?? 'NOT_ASSESSED'] ?? item.my_status }}<span v-if="item.my_score !== null"> · {{ item.my_score }} điểm</span></p>
          <p v-if="item.my_feedback" class="whitespace-pre-wrap">{{ item.my_feedback }}</p>
        </template>
      </div>
    </article>
    <dialog ref="confirmation" aria-labelledby="roadmap-remove-title" class="m-auto w-[calc(100%-2rem)] max-w-md space-y-3 rounded-2xl bg-white p-4 shadow-xl backdrop:bg-slate-900/50" @cancel="busy && $event.preventDefault()">
      <h3 id="roadmap-remove-title" class="font-bold">Xác nhận xóa khỏi lộ trình</h3>
      <p class="text-sm">
        Xóa “{{ deletion?.title }}” sẽ xóa {{ deletion?.kind === 'phase' ? 'các mục học và đánh giá trong giai đoạn' : 'danh sách được giao và đánh giá của mục học' }}.
      </p>
      <div class="flex flex-wrap gap-2">
        <button type="button" :class="[button, 'bg-red-700 text-white']" :disabled="busy" @click="remove">Xác nhận xóa lộ trình</button>
        <button type="button" :class="button" :disabled="busy" @click="confirmation?.close()">Hủy</button>
      </div>
    </dialog>
    <dialog ref="historyDialog" aria-labelledby="roadmap-history-title" class="m-auto max-h-[85vh] w-[calc(100%-2rem)] max-w-lg space-y-3 overflow-y-auto rounded-2xl bg-white p-5 shadow-xl backdrop:bg-slate-900/50">
      <div class="flex items-center justify-between gap-2">
        <h3 id="roadmap-history-title" class="font-bold text-slate-900">Lịch sử đánh giá · {{ historyTitle }}</h3>
        <button type="button" :class="button" @click="historyDialog?.close()">Đóng</button>
      </div>
      <p v-if="historyBusy" role="status" class="text-sm text-slate-600">Đang tải lịch sử…</p>
      <p v-else-if="!historyLogs.length" class="text-sm text-slate-600">Chưa có lịch sử đánh giá.</p>
      <ul v-else class="divide-y divide-slate-200 text-sm">
        <li v-for="(log, idx) in historyLogs" :key="idx" class="space-y-1 py-2.5">
          <div class="flex flex-wrap items-center justify-between gap-2">
            <span class="font-semibold">{{ statusLabels[log.status] ?? log.status }}<span v-if="log.score !== null"> · {{ log.score }} điểm</span></span>
            <span v-if="log.evaluated_at" class="text-xs text-slate-500">{{ new Date(log.evaluated_at).toLocaleString('vi-VN') }}</span>
          </div>
          <p v-if="log.feedback" class="whitespace-pre-wrap text-slate-700">{{ log.feedback }}</p>
          <p v-if="log.evaluated_by_name" class="text-xs text-slate-500">Người đánh giá: {{ log.evaluated_by_name }}</p>
        </li>
      </ul>
    </dialog>
  </section>
</template>

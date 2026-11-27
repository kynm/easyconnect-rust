<script setup lang="ts">
import { computed, onMounted, ref } from 'vue'
import { apiRequest } from '../services/api'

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
const emit = defineEmits<{ phasesChanged: [phases: RoadmapPhase[]] }>()
const url = computed(() => `${props.endpoint}/roadmap`)
const items = ref<Item[]>([])
const progress = ref<{ assigned_count: number; achieved_count: number; progress_percent: number }>()
const roster = ref<Student[]>([])
const opened = ref('')
const editing = ref('')
const phaseTitle = ref('')
const editingPhase = ref('')
const phaseDraft = ref({ title: '', expected_completion_date: '', note: '' })
const newItem = ref({ phase: '', title: '', description: '', date: '', everyone: true, students: [] as string[] })
const editingItem = ref('')
const itemDraft = ref({ title: '', description: '', date: '', active: true, syncRoster: false, students: [] as string[] })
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
  return run(async () => {
    const phases = [...props.phases]
    const index = phases.findIndex(row => row.public_id === phase.public_id)
    if (index < 0 || !phases[index + offset]) return
    phases.splice(index, 1)
    phases.splice(index + offset, 0, phase)
    const ordered = await apiRequest<RoadmapPhase[]>(`${url.value}/reorder`, {
      method: 'PATCH',
      body: JSON.stringify({ items: phases.map((row, position) => ({ public_id: row.public_id, sort_order: position + 1 })) }),
    })
    emit('phasesChanged', ordered)
    message.value = 'Đã cập nhật thứ tự lộ trình.'
  })
}

function startItem(phase: string) {
  newItem.value = { phase, title: '', description: '', date: '', everyone: true, students: [] }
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
  return run(async () => {
    const ordered = phaseItems(item.phase_public_id)
    const index = ordered.findIndex(current => current.public_id === item.public_id)
    if (index < 0 || !ordered[index + offset]) return
    ordered.splice(index, 1)
    ordered.splice(index + offset, 0, item)
    await apiRequest(`${url.value}/phases/${item.phase_public_id}/sub-items/reorder`, {
      method: 'PATCH',
      body: JSON.stringify({ public_ids: ordered.map(current => current.public_id) }),
    })
    await loadItems()
    message.value = 'Đã cập nhật thứ tự mục học.'
  })
}

async function loadRoster(id: string) {
  roster.value = await apiRequest<Student[]>(`${url.value}/sub-items/${id}/students`)
}

function openRoster(id: string) {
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

    <div v-if="progress" class="rounded-xl border bg-white p-4 text-sm">
      <p>Tiến độ của bạn · {{ progress.achieved_count }}/{{ progress.assigned_count }} mục đạt yêu cầu</p>
      <progress class="mt-2 w-full" max="100" :value="progress.progress_percent" aria-label="Tiến độ lộ trình">{{ progress.progress_percent }}%</progress>
    </div>
    <p v-if="!phases.length" class="rounded-xl border bg-white p-4 text-sm text-slate-600">Chưa có lộ trình học tập.</p>
    <article v-for="(phase, index) in phases" :key="phase.public_id" class="space-y-3 rounded-xl border bg-white p-4">
      <header class="flex flex-wrap items-center justify-between gap-2">
        <div>
          <h3 class="font-bold">{{ phase.title }}</h3>
          <p v-if="phase.note" class="text-sm text-slate-600">{{ phase.note }}</p>
          <p v-if="phase.expected_completion_date" class="text-sm text-slate-600">
            Hạn dự kiến <time :datetime="phase.expected_completion_date">{{ phase.expected_completion_date.split('-').reverse().join('/') }}</time>
          </p>
        </div>
        <span class="rounded bg-slate-100 px-2 py-1 text-xs">{{ phase.is_completed ? 'Hoàn thành' : 'Đang học' }}</span>
        <button v-if="staff" type="button" :class="button" :disabled="busy" @click="startItem(phase.public_id)">Thêm mục học</button>
      </header>
      <div v-if="staff" class="flex flex-wrap gap-2">
        <button type="button" :class="button" :disabled="busy" @click="startPhaseEdit(phase)">Sửa giai đoạn</button>
        <button type="button" :class="button" :disabled="busy" @click="markPhase(phase)">{{ phase.is_completed ? 'Bỏ đánh dấu hoàn thành' : 'Đánh dấu hoàn thành' }}</button>
        <button type="button" :class="button" :disabled="busy || index === 0" @click="movePhase(phase, -1)">Chuyển lên</button>
        <button type="button" :class="button" :disabled="busy || index === phases.length - 1" @click="movePhase(phase, 1)">Chuyển xuống</button>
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
      <div v-for="(item, index) in phaseItems(phase.public_id)" :key="item.public_id" class="space-y-2 rounded-lg border p-3 text-sm">
        <h4 class="break-words font-semibold">{{ item.title }} <span v-if="!item.is_active" class="rounded bg-slate-100 px-2 py-1 text-xs">Đã ẩn</span></h4>
        <p v-if="item.description" class="whitespace-pre-wrap text-slate-700">{{ item.description }}</p>
        <p v-if="item.expected_completion_date">Hạn dự kiến · <time :datetime="item.expected_completion_date">{{ item.expected_completion_date.split('-').reverse().join('/') }}</time></p>
        <template v-if="staff">
          <div class="flex flex-wrap gap-2">
            <button type="button" :class="button" :disabled="busy" @click="editItem(item)">Sửa mục học</button>
            <button type="button" :class="button" :disabled="busy" @click="duplicateItem(item)">Nhân bản</button>
            <button type="button" :class="button" :disabled="busy || index === 0" @click="moveItem(item, -1)">Chuyển mục lên</button>
            <button type="button" :class="button" :disabled="busy || index === phaseItems(phase.public_id).length - 1" @click="moveItem(item, 1)">Chuyển mục xuống</button>
            <button v-if="item.is_active" type="button" :class="button" :disabled="busy" :aria-expanded="opened === item.public_id" @click="openRoster(item.public_id)">Đánh giá học sinh</button>
          </div>
          <form v-if="editingItem === item.public_id" class="space-y-2 rounded-lg border p-3" @submit.prevent="updateItem(item)">
            <label class="block">Tên mục học <input v-model="itemDraft.title" :class="input" required minlength="2" maxlength="255" /></label>
            <label class="block">Mô tả <textarea v-model="itemDraft.description" :class="input" maxlength="2000" /></label>
            <label class="block">Hạn dự kiến <input v-model="itemDraft.date" :class="input" type="date" /></label>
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
            <div v-for="student in roster" :key="student.public_id" class="border-t py-2">
              <div class="flex flex-wrap items-center justify-between gap-2">
                <p>{{ student.name }} · {{ statusLabels[student.status ?? 'NOT_ASSESSED'] ?? student.status }}
                  <span v-if="student.status && !student.is_published"> · Nháp</span>
                </p>
                <button type="button" :class="button" :disabled="busy" @click="edit(student)">Sửa đánh giá</button>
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
  </section>
</template>

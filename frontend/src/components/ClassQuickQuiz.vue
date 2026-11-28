<script setup lang="ts">
import { computed, ref } from 'vue'
import { apiRequest } from '../services/api'

interface Bank {
  public_id: string
  name: string
  available: number
}
interface Rule {
  bank_public_id: string
  count: number
}
interface SampleQuestion {
  bank_name: string
  content: string
  question_type: string
  group: [string, string] | null
  options: { content: string; is_correct: boolean }[]
}

const props = defineProps<{ endpoint: string; className: string }>()
const emit = defineEmits<{ created: [] }>()
const dialog = ref<HTMLDialogElement>()
const banks = ref<Bank[]>([])
const rules = ref<Rule[]>([])
const bankToAdd = ref('')
const step = ref(1)
const busy = ref(false)
const error = ref('')
const sample = ref<SampleQuestion[]>([])
const endpoint = computed(() => `${props.endpoint}/quick-quizzes`)
const availableBanks = computed(() => banks.value.filter(bank => bank.available > 0 &&
  !rules.value.some(rule => rule.bank_public_id === bank.public_id)))
const bankById = computed(() => new Map(banks.value.map(bank => [bank.public_id, bank])))
const questionCount = computed(() => rules.value.reduce((total, rule) => total + Number(rule.count), 0))
const field = 'min-h-[44px] w-full rounded-xl border border-slate-300 px-3 py-2 text-sm'
const button = 'min-h-[44px] rounded-xl border border-slate-300 px-3 text-sm font-semibold disabled:opacity-50'
const steps = ['Nguồn câu hỏi', 'Thiết lập', 'Xác nhận']

function localDate(date: Date) {
  return new Date(date.getTime() - date.getTimezoneOffset() * 60000).toISOString().slice(0, 16)
}

function defaults() {
  const now = new Date()
  const date = new Intl.DateTimeFormat('vi-VN', { day: '2-digit', month: '2-digit' }).format(now)
  return {
    title: `Kiểm tra nhanh - ${props.className} - ${date}`.slice(0, 200),
    open_at: localDate(now),
    close_at: localDate(new Date(now.getTime() + 7200000)),
    duration_minutes: 15,
    attempt_limit: 1,
    shuffle_questions: true,
    shuffle_options: true,
    retake_mode: 'NEW_QUESTIONS',
  }
}

const form = ref(defaults())

function addBank(publicId: string) {
  const bank = availableBanks.value.find(row => row.public_id === publicId)
  if (!bank) return
  rules.value.push({ bank_public_id: bank.public_id, count: Math.min(5, bank.available) })
  bankToAdd.value = ''
  error.value = ''
}

async function open() {
  form.value = defaults()
  banks.value = []
  rules.value = []
  sample.value = []
  step.value = 1
  error.value = ''
  dialog.value?.showModal()
  busy.value = true
  try {
    banks.value = await apiRequest<Bank[]>(`${endpoint.value}/banks`)
    const first = availableBanks.value[0]
    if (first) addBank(first.public_id)
  } catch (cause) {
    error.value = cause instanceof Error ? cause.message : 'Không thể tải ngân hàng câu hỏi.'
  } finally {
    busy.value = false
  }
}

async function next() {
  if (busy.value) return
  error.value = ''
  if (step.value === 1) {
    if (!questionCount.value || questionCount.value > 500) {
      error.value = 'Chọn từ 1 đến 500 câu hỏi.'
      return
    }
    step.value = 2
    return
  }
  busy.value = true
  try {
    const body = JSON.stringify({
      ...form.value, rules: rules.value,
      open_at: new Date(form.value.open_at).toISOString(),
      close_at: form.value.close_at ? new Date(form.value.close_at).toISOString() : null,
    })
    if (step.value === 2) {
      sample.value = await apiRequest<SampleQuestion[]>(`${endpoint.value}/preview`, { method: 'POST', body })
      step.value = 3
    } else {
      await apiRequest(endpoint.value, { method: 'POST', body })
      dialog.value?.close()
      emit('created')
    }
  } catch (cause) {
    error.value = cause instanceof Error ? cause.message : 'Không thể lưu bài kiểm tra nhanh.'
  } finally {
    busy.value = false
  }
}

defineExpose({ open })
</script>

<template>
  <dialog ref="dialog" aria-labelledby="quick-quiz-title" class="m-auto max-h-[90vh] w-[calc(100%-2rem)] max-w-3xl overflow-y-auto rounded-2xl bg-white p-4 shadow-xl backdrop:bg-slate-900/50 sm:p-6" @cancel="busy && $event.preventDefault()">
    <header class="flex flex-wrap items-center justify-between gap-2">
      <h3 id="quick-quiz-title" class="font-bold">Kiểm tra nhanh</h3>
      <button type="button" :class="button" :disabled="busy" @click="dialog?.close()">Đóng</button>
    </header>
    <ol class="my-4 grid grid-cols-3 gap-1" aria-label="Các bước tạo kiểm tra nhanh">
      <li v-for="(label, index) in steps" :key="label" :aria-current="step === index + 1 ? 'step' : undefined" class="rounded-lg px-2 py-2 text-center text-sm" :class="step === index + 1 ? 'bg-blue-700 text-white' : 'bg-slate-100 text-slate-700'">{{ label }}</li>
    </ol>
    <form class="space-y-4" @submit.prevent="next">
      <section v-if="step === 1" class="space-y-3">
        <label class="grid gap-1 text-sm">Tiêu đề <input v-model.trim="form.title" :class="field" minlength="3" maxlength="200" required></label>
        <div v-if="availableBanks.length" class="flex flex-wrap items-end gap-2">
          <label class="grid min-w-0 flex-1 gap-1 text-sm">Ngân hàng câu hỏi
            <select v-model="bankToAdd" :class="field">
              <option value="">Chọn ngân hàng</option>
              <option v-for="bank in availableBanks" :key="bank.public_id" :value="bank.public_id">{{ bank.name }} ({{ bank.available }} câu)</option>
            </select>
          </label>
          <button type="button" :class="button" :disabled="!bankToAdd || busy" @click="addBank(bankToAdd)">Thêm ngân hàng</button>
        </div>
        <p v-if="!rules.length && !busy" class="text-sm text-slate-600">
          {{ availableBanks.length ? 'Chọn ít nhất một ngân hàng.' : 'Chưa có ngân hàng với câu hỏi khả dụng.' }}
        </p>
        <ul class="space-y-2">
          <li v-for="(rule, index) in rules" :key="rule.bank_public_id" class="flex flex-wrap items-end gap-2 rounded-xl border p-3">
            <label class="grid min-w-0 flex-1 gap-1 break-words text-sm font-semibold">
              Số câu từ {{ bankById.get(rule.bank_public_id)?.name }}
              <input v-model.number="rule.count" type="number" min="1" :max="bankById.get(rule.bank_public_id)?.available" :class="field" required>
            </label>
            <button type="button" :class="button" @click="rules.splice(index, 1)">Bỏ ngân hàng</button>
          </li>
        </ul>
        <p class="text-sm font-semibold">Tổng số câu {{ questionCount }}</p>
      </section>
      <section v-else-if="step === 2" class="grid grid-cols-1 gap-3 sm:grid-cols-2">
        <label class="grid gap-1 text-sm">Thời lượng (phút) <input v-model.number="form.duration_minutes" type="number" min="1" max="300" :class="field" required></label>
        <label class="grid gap-1 text-sm">Số lượt làm <input v-model.number="form.attempt_limit" type="number" min="1" max="99" :class="field" required></label>
        <label class="grid min-w-0 gap-1 text-sm">Mở lúc <input v-model="form.open_at" type="datetime-local" :class="field" required></label>
        <label class="grid min-w-0 gap-1 text-sm">Đóng lúc <input v-model="form.close_at" type="datetime-local" :class="field"></label>
        <label class="grid gap-1 text-sm sm:col-span-2">Lượt làm tiếp theo
          <select v-model="form.retake_mode" :class="field">
            <option value="NEW_QUESTIONS">Rút bộ câu hỏi mới</option>
            <option value="KEEP_QUESTIONS">Giữ bộ câu hỏi của lượt trước</option>
          </select>
        </label>
        <label class="flex min-h-[44px] items-center gap-2 text-sm"><input v-model="form.shuffle_questions" type="checkbox"> Xáo trộn câu hỏi</label>
        <label class="flex min-h-[44px] items-center gap-2 text-sm"><input v-model="form.shuffle_options" type="checkbox"> Xáo trộn phương án</label>
      </section>
      <section v-else class="space-y-3">
        <div class="rounded-xl bg-blue-50 p-3 text-sm text-blue-950">
          <p class="font-bold">{{ form.title }}</p>
          <p>{{ questionCount }} câu · {{ form.duration_minutes }} phút · {{ form.attempt_limit }} lượt</p>
          <p>Hiện điểm và đáp án sau khi đề đóng.</p>
        </div>
        <h4 class="font-semibold">Xem trước câu hỏi mẫu</h4>
        <ol class="space-y-2">
          <li v-for="(question, index) in sample" :key="index" class="space-y-2 rounded-xl border p-3 text-sm">
            <p class="text-slate-600">{{ question.bank_name }}</p>
            <details v-if="question.group" class="rounded-lg bg-slate-50 p-2">
              <summary class="min-h-[44px] cursor-pointer py-2 font-semibold">{{ question.group[0] }}</summary>
              <p class="whitespace-pre-wrap break-words">{{ question.group[1] }}</p>
            </details>
            <p class="whitespace-pre-wrap break-words font-semibold">{{ index + 1 }}. {{ question.content }}</p>
            <ul class="list-disc pl-5">
              <li v-for="(option, optionIndex) in question.options" :key="optionIndex" class="whitespace-pre-wrap break-words" :class="option.is_correct ? 'font-semibold text-emerald-800' : ''">
                {{ option.content }}<span v-if="option.is_correct"> · Đáp án đúng</span>
              </li>
            </ul>
          </li>
        </ol>
      </section>
      <p v-if="error" role="alert" class="text-sm text-red-700">{{ error }}</p>
      <p v-if="busy" role="status" class="text-sm text-slate-600">Đang xử lý…</p>
      <footer class="flex flex-wrap justify-end gap-2">
        <button v-if="step > 1" type="button" :class="button" :disabled="busy" @click="step--; error = ''">Quay lại</button>
        <button type="submit" :class="[button, 'bg-blue-700 text-white']" :disabled="busy || !rules.length">{{ step === 3 ? 'Giao kiểm tra nhanh' : step === 2 ? 'Xem trước đề' : 'Tiếp tục' }}</button>
      </footer>
    </form>
  </dialog>
</template>

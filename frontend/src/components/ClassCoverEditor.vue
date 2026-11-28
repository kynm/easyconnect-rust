<script setup lang="ts">
import { computed, nextTick, onUnmounted, ref, shallowRef, watch } from 'vue'
import { apiRequest, apiUpload } from '../services/api'

const props = defineProps<{ endpoint: string; hasCover: boolean }>()
const emit = defineEmits<{ changed: [hasCover: boolean] }>()
const dialog = ref<HTMLDialogElement>()
const canvas = ref<HTMLCanvasElement>()
const bitmap = shallowRef<ImageBitmap>()
const x = ref(50)
const y = ref(50)
const zoom = ref(1)
const busy = ref(false)
const error = ref('')
const removeCover = ref(false)
const url = computed(() => `${props.endpoint}/cover`)
const button = 'min-h-[44px] rounded-xl border border-slate-300 px-3 text-sm font-semibold disabled:opacity-50'

function draw() {
  const image = bitmap.value
  const context = canvas.value?.getContext('2d')
  if (!image || !context) return
  const scale = Math.max(1200 / image.width, 320 / image.height) * zoom.value
  const w = 1200 / scale
  const h = 320 / scale
  context.fillStyle = '#fff'
  context.fillRect(0, 0, 1200, 320)
  context.drawImage(image, (image.width - w) * x.value / 100, (image.height - h) * y.value / 100, w, h, 0, 0, 1200, 320)
}

watch([x, y, zoom], draw)

function reset() {
  bitmap.value?.close()
  bitmap.value = undefined
  x.value = 50
  y.value = 50
  zoom.value = 1
  removeCover.value = false
  error.value = ''
}

function open() {
  reset()
  dialog.value?.showModal()
}

async function select(blob: Blob) {
  if (!['image/jpeg', 'image/png', 'image/webp'].includes(blob.type) || blob.size > 5 * 1024 * 1024) {
    error.value = 'Chọn ảnh JPEG, PNG hoặc WebP tối đa 5 MiB.'
    return
  }
  try {
    const image = await createImageBitmap(blob)
    if (image.width > 8192 || image.height > 8192 || image.width * image.height > 16_000_000) {
      image.close()
      throw new Error('Kích thước ảnh vượt giới hạn.')
    }
    reset()
    bitmap.value = image
    await nextTick()
    draw()
  } catch (cause) {
    error.value = cause instanceof Error ? cause.message : 'Không thể mở ảnh.'
  }
}

async function selectExisting() {
  busy.value = true
  try {
    const response = await fetch(url.value, { cache: 'no-store' })
    if (!response.ok) throw new Error('Không thể mở ảnh bìa hiện tại.')
    await select(await response.blob())
  } catch (cause) {
    error.value = cause instanceof Error ? cause.message : 'Không thể mở ảnh bìa hiện tại.'
  } finally {
    busy.value = false
  }
}

async function choose(event: Event) {
  const input = event.target as HTMLInputElement
  const file = input.files?.[0]
  input.value = ''
  if (!file) return
  busy.value = true
  await select(file)
  busy.value = false
}

async function save() {
  if (busy.value) return
  busy.value = true
  error.value = ''
  try {
    if (removeCover.value) await apiRequest(url.value, { method: 'DELETE' })
    else if (canvas.value) {
      const surface = canvas.value
      const blob = await new Promise<Blob | null>(resolve => surface.toBlob(resolve, 'image/jpeg', 0.92))
      if (!blob) throw new Error('Không thể tạo ảnh bìa.')
      const body = new FormData()
      body.append('file', blob, 'anh-bia.jpg')
      await apiUpload(url.value, body)
    } else return
    emit('changed', !removeCover.value)
    dialog.value?.close()
  } catch (cause) {
    error.value = cause instanceof Error ? cause.message : 'Không thể lưu ảnh bìa.'
  } finally {
    busy.value = false
  }
}

onUnmounted(reset)
</script>

<template>
  <div>
    <button type="button" class="min-h-[44px] rounded-xl bg-white px-4 text-sm font-bold text-slate-700 hover:bg-slate-50" @click="open">Ảnh bìa lớp</button>
    <dialog ref="dialog" aria-labelledby="class-cover-title" class="m-auto max-h-[90vh] w-[calc(100%-2rem)] max-w-2xl space-y-4 overflow-auto rounded-2xl bg-white p-4 text-slate-900 shadow-xl backdrop:bg-slate-900/50" @cancel="busy && $event.preventDefault()">
      <header class="flex flex-wrap items-center justify-between gap-2">
        <h2 id="class-cover-title" class="font-bold">Ảnh bìa lớp</h2>
        <button type="button" :class="button" :disabled="busy" @click="dialog?.close()">Đóng</button>
      </header>
      <label class="block text-sm">Chọn ảnh bìa
        <input type="file" accept="image/jpeg,image/png,image/webp" :disabled="busy" class="block min-h-[44px] w-full" @change="choose">
      </label>
      <div v-if="hasCover" class="flex flex-wrap gap-2">
        <button type="button" :class="button" :disabled="busy" @click="selectExisting">Cắt lại ảnh hiện tại</button>
        <button type="button" :class="button" :disabled="busy" @click="reset(); removeCover = true">Gỡ ảnh bìa</button>
      </div>
      <div v-if="bitmap" class="space-y-2">
        <canvas ref="canvas" width="1200" height="320" class="h-auto w-full rounded-lg border" aria-label="Xem trước ảnh bìa" />
        <label class="grid gap-1 text-sm">Thu phóng <input v-model.number="zoom" type="range" min="1" max="3" step="0.05" class="min-h-[44px]"></label>
        <label class="grid gap-1 text-sm">Vị trí ngang <input v-model.number="x" type="range" min="0" max="100" class="min-h-[44px]"></label>
        <label class="grid gap-1 text-sm">Vị trí dọc <input v-model.number="y" type="range" min="0" max="100" class="min-h-[44px]"></label>
      </div>
      <img v-else-if="hasCover && !removeCover" :src="url" alt="" class="aspect-[15/4] w-full rounded-lg object-cover">
      <p v-if="removeCover" class="text-sm">Ảnh bìa sẽ được gỡ khi lưu.</p>
      <p v-if="error" role="alert" class="text-sm text-red-700">{{ error }}</p>
      <button type="button" :class="[button, 'bg-blue-700 text-white']" :disabled="busy || (!bitmap && !removeCover)" @click="save">Lưu ảnh bìa</button>
    </dialog>
  </div>
</template>

<script setup lang="ts">
export type LinkKind = 'NONE' | 'LESSON' | 'ASSIGNMENT' | 'QUIZ' | 'RESOURCE' | 'URL'
export type LinkOption = { kind: LinkKind; public_id: string; title: string }
export type LinkDraft = { kind: LinkKind; public_id: string; url: string }

defineProps<{ options: LinkOption[]; loading: boolean; error: string }>()
const model = defineModel<LinkDraft>({ required: true })
const kinds: Record<LinkKind, string> = {
  NONE: 'Không liên kết', LESSON: 'Bài giảng', ASSIGNMENT: 'Bài tập',
  QUIZ: 'Đề kiểm tra', RESOURCE: 'Tài liệu học tập', URL: 'Đường dẫn ngoài',
}
const field = 'w-full min-h-[44px] rounded-lg border border-slate-300 px-3 py-2 text-sm'
</script>

<template>
  <fieldset class="grid gap-2 rounded-lg bg-slate-50 p-3 sm:grid-cols-2">
    <legend class="px-1 text-sm font-semibold">Nội dung liên kết</legend>
    <label class="grid gap-1 text-sm">Loại nội dung
      <select v-model="model.kind" :class="field" @change="model.public_id = ''; model.url = ''">
        <option v-for="(label, kind) in kinds" :key="kind" :value="kind">{{ label }}</option>
      </select>
    </label>
    <label v-if="model.kind === 'URL'" class="grid gap-1 text-sm">Đường dẫn liên kết
      <input v-model.trim="model.url" type="url" maxlength="500" :class="field" required>
    </label>
    <label v-else-if="model.kind !== 'NONE'" class="grid gap-1 text-sm">Chọn nội dung của lớp
      <select v-model="model.public_id" :class="field" :disabled="loading" required>
        <option value="">{{ loading ? 'Đang tải…' : 'Chọn nội dung' }}</option>
        <option v-for="option in options.filter(item => item.kind === model.kind)"
          :key="option.public_id" :value="option.public_id">{{ option.title }}</option>
      </select>
    </label>
    <p v-if="error" role="alert" class="text-sm text-red-700 sm:col-span-2">{{ error }}</p>
  </fieldset>
</template>

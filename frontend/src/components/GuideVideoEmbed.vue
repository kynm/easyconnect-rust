<script setup lang="ts">
import type { GuideVideo } from '../data/publicContent'

defineProps<{ video: GuideVideo }>()
</script>

<template>
  <div class="space-y-3">
    <div class="flex flex-wrap items-center justify-between gap-3">
      <h2 class="text-xl font-bold text-slate-900 sm:text-2xl">{{ video.title }}</h2>
      <a :href="video.watch_url" target="_blank" rel="noopener noreferrer" class="text-sm font-semibold text-blue-600 hover:underline">Xem trên YouTube</a>
    </div>
    <p v-if="video.note" class="text-sm leading-relaxed text-slate-600">{{ video.note }}</p>
    <div class="relative aspect-video overflow-hidden rounded-lg bg-black">
      <iframe :src="video.embed_url" :title="video.title" loading="lazy" class="absolute inset-0 h-full w-full border-0"
        referrerpolicy="strict-origin-when-cross-origin" allow="accelerometer; autoplay; encrypted-media; gyroscope; picture-in-picture" allowfullscreen />
    </div>
  </div>
</template>

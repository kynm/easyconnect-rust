<script setup lang="ts">
import '../assets/home-accordion.css'

defineProps<{
  items: readonly { q: string; a: string }[]
  group: string
  openFirst?: boolean
}>()
</script>

<template>
  <!-- Lucian UX/UI Prompt #044 · MIT License (c) 2026 Seokwoooo · https://lucianlabs.dev/uxui-prompt/#044 -->
  <div class="ec-faq">
    <details v-for="(item, index) in items" :key="item.q" class="ec-faq-item" :name="group" :open="openFirst && index === 0">
      <summary>
        <h2>{{ item.q }}</h2>
        <span class="ec-faq-toggle" aria-hidden="true" />
      </summary>
      <p>{{ item.a }}</p>
    </details>
  </div>
</template>

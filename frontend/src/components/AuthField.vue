<script setup lang="ts">
defineOptions({ inheritAttrs: false })
defineProps<{ id: string; label: string; hint?: string }>()
const model = defineModel<string>({ required: true })
</script>

<template>
  <div class="ec-auth-field">
    <input :id="id" v-model="model" :name="id" placeholder=" " :aria-describedby="hint ? `${id}-hint` : undefined" v-bind="$attrs" />
    <label :for="id">{{ label }}</label>
    <p v-if="hint" :id="`${id}-hint`" class="ec-field-hint">{{ hint }}</p>
  </div>
</template>

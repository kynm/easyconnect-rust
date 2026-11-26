<script setup lang="ts">
import { computed } from 'vue'
import { useRoute } from 'vue-router'
import PublicShell from '../components/PublicShell.vue'
import { GUIDE_ARTICLES } from '../data/publicContent'

const route = useRoute()
const article = computed(() =>
  GUIDE_ARTICLES.find(
    (g) => g.role === String(route.params.role) && g.slug === String(route.params.slug)
  )
)
</script>

<template>
  <PublicShell>
    <div class="mx-auto max-w-4xl px-4 py-10">
      <div class="mb-4 text-xs text-slate-500">
        <router-link to="/huong-dan" class="font-semibold text-blue-600 hover:underline">
          ← Quay lại Trung tâm Hướng dẫn
        </router-link>
      </div>

      <div v-if="!article" class="rounded-2xl border border-slate-200 bg-white p-8 text-center">
        <h1 class="text-xl font-bold text-slate-900">Không tìm thấy bài hướng dẫn</h1>
        <router-link to="/huong-dan" class="mt-4 inline-block text-sm font-semibold text-blue-600">
          Xem tất cả hướng dẫn
        </router-link>
      </div>

      <article v-else class="space-y-6">
        <header class="rounded-2xl border border-slate-200 bg-white p-6 shadow-sm sm:p-8">
          <span class="rounded-full bg-blue-50 px-3 py-1 text-xs font-bold text-blue-700">
            {{ article.roleLabel }} · {{ article.badge }}
          </span>
          <h1 class="mt-3 text-2xl font-extrabold text-slate-900 sm:text-3xl">{{ article.title }}</h1>
          <p class="mt-2 text-sm text-slate-600">{{ article.description }}</p>
        </header>

        <section
          v-for="step in article.steps"
          :key="step.number"
          class="rounded-2xl border border-slate-200 bg-white p-6 shadow-sm"
        >
          <h2 class="text-base font-bold text-slate-900">
            Bước {{ step.number }}: {{ step.title }}
          </h2>
          <p class="mt-2 text-sm text-slate-600">{{ step.action }}</p>
          <figure class="mt-4 overflow-hidden rounded-xl border border-slate-200 bg-slate-50 p-2">
            <img :src="step.image" :alt="step.caption" class="mx-auto max-h-96 w-auto rounded-lg object-contain" />
            <figcaption class="mt-2 text-center text-xs text-slate-500">
              {{ step.caption }} ({{ step.viewport }})
            </figcaption>
          </figure>
        </section>
      </article>
    </div>
  </PublicShell>
</template>

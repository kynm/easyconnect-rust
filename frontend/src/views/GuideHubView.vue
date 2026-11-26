<script setup lang="ts">
import { computed, ref } from 'vue'
import { useRoute } from 'vue-router'
import PublicShell from '../components/PublicShell.vue'
import { GUIDE_ARTICLES } from '../data/publicContent'

const route = useRoute()
const selectedRole = ref<'giao-vien' | 'hoc-sinh'>(
  route.params.role === 'hoc-sinh' ? 'hoc-sinh' : 'giao-vien'
)
const keyword = ref('')

const filteredGuides = computed(() => {
  const roleParam = route.params.role as string | undefined
  const activeRole = roleParam === 'hoc-sinh' || roleParam === 'giao-vien' ? roleParam : selectedRole.value
  const q = keyword.value.trim().toLowerCase()
  return GUIDE_ARTICLES.filter((g) => {
    if (g.role !== activeRole) return false
    if (!q) return true
    return g.title.toLowerCase().includes(q) || g.description.toLowerCase().includes(q)
  })
})
</script>

<template>
  <PublicShell>
    <div class="mx-auto max-w-6xl space-y-6 px-4 py-10">
      <header class="ec-banner-gradient rounded-2xl p-6 sm:p-10">
        <h1 class="text-2xl font-extrabold text-slate-900 sm:text-3xl">Trung tâm Hướng dẫn EasyConnect</h1>
        <p class="mt-2 text-sm text-slate-600">
          Hướng dẫn từng bước dành cho Giáo viên và Học sinh theo đúng các chức năng đang hoạt động.
        </p>

        <div class="mt-5 flex flex-wrap items-center gap-3">
          <button
            type="button"
            class="min-h-[44px] rounded-xl px-4 text-sm font-semibold"
            :class="selectedRole === 'giao-vien' ? 'bg-blue-600 text-white' : 'border border-slate-200 bg-white text-slate-700'"
            @click="selectedRole = 'giao-vien'"
          >
            Hướng dẫn Giáo viên
          </button>
          <button
            type="button"
            class="min-h-[44px] rounded-xl px-4 text-sm font-semibold"
            :class="selectedRole === 'hoc-sinh' ? 'bg-blue-600 text-white' : 'border border-slate-200 bg-white text-slate-700'"
            @click="selectedRole = 'hoc-sinh'"
          >
            Hướng dẫn Học sinh
          </button>
          <input
            v-model="keyword"
            type="search"
            placeholder="Tìm bài hướng dẫn..."
            class="min-h-[44px] flex-1 rounded-xl border border-slate-300 bg-white px-4 text-sm"
          />
        </div>
      </header>

      <div class="grid grid-cols-1 gap-4 sm:grid-cols-2 lg:grid-cols-3">
        <router-link
          v-for="guide in filteredGuides"
          :key="`${guide.role}-${guide.slug}`"
          :to="`/huong-dan/${guide.role}/${guide.slug}`"
          class="flex flex-col justify-between rounded-2xl border border-slate-200 bg-white p-5 shadow-sm transition hover:border-blue-300"
        >
          <div>
            <span class="inline-flex rounded-full bg-blue-50 px-2.5 py-0.5 text-xs font-semibold text-blue-700">
              {{ guide.badge }}
            </span>
            <h2 class="mt-2 font-bold text-slate-900">{{ guide.title }}</h2>
            <p class="mt-2 text-sm text-slate-600">{{ guide.description }}</p>
          </div>
          <span class="mt-4 text-xs font-bold text-blue-600">Xem hướng dẫn →</span>
        </router-link>
      </div>
    </div>
  </PublicShell>
</template>

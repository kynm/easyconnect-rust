<script setup lang="ts">
import { computed, ref, watch } from 'vue'
import { useRoute } from 'vue-router'
import GuideVideoEmbed from '../components/GuideVideoEmbed.vue'
import { GUIDE_ARTICLES, GUIDE_INTRO_VIDEOS, normalizeGuideRole, type GuideRole } from '../data/publicContent'
import { useAuthStore } from '../stores/auth'

const route = useRoute()
const auth = useAuthStore()
const rolePage = computed(() => typeof route.params.role === 'string')
const activeRole = ref<GuideRole>('giao-vien')
const keyword = ref('')
const roles = [{ key: 'giao-vien', label: 'Giáo viên' }, { key: 'hoc-sinh', label: 'Học sinh' }] as const

watch(() => [route.params.role, route.query.role], ([role, selected]) => {
  activeRole.value = normalizeGuideRole(role ?? selected ?? auth.user?.active_workspace_role)
  keyword.value = ''
}, { immediate: true })

const roleLabel = computed(() => activeRole.value === 'giao-vien' ? 'Giáo viên' : 'Học sinh')
const filteredGuides = computed(() => {
  const query = keyword.value.trim().toLocaleLowerCase('vi')
  return GUIDE_ARTICLES.filter(guide => guide.role === activeRole.value &&
    [guide.title, guide.description, ...guide.keywords].join(' ').toLocaleLowerCase('vi').includes(query))
})
</script>

<template>
  <div class="ec-public-copy text-slate-700">
    <div class="border-b border-slate-200 bg-white py-3">
      <div class="mx-auto flex max-w-6xl flex-wrap items-center justify-between gap-2 px-4 text-xs text-slate-500 sm:px-6 lg:px-8">
        <nav aria-label="Đường dẫn" class="flex flex-wrap items-center gap-2">
          <RouterLink to="/" class="hover:text-blue-600">Trang chủ</RouterLink>
          <span aria-hidden="true">›</span>
          <RouterLink v-if="rolePage" to="/huong-dan" class="hover:text-blue-600">Hướng dẫn</RouterLink>
          <span v-if="rolePage" aria-hidden="true">›</span>
          <span aria-current="page" class="font-semibold text-slate-800">{{ rolePage ? roleLabel : 'Trung tâm Hướng dẫn' }}</span>
        </nav>
        <RouterLink :to="rolePage ? '/huong-dan' : '/'" class="font-bold text-blue-600 hover:underline">{{ rolePage ? '← Tất cả hướng dẫn' : '← Về trang chủ' }}</RouterLink>
      </div>
    </div>
    <main class="min-h-screen bg-slate-50 py-12">
      <div class="mx-auto max-w-6xl space-y-10 px-4 sm:px-6 lg:px-8">
        <template v-if="!rolePage">
          <section v-for="video in GUIDE_INTRO_VIDEOS" :key="video.id" :id="video.id === GUIDE_INTRO_VIDEOS[0].id ? 'gioi-thieu' : 'huong-dan-nhanh'">
            <GuideVideoEmbed :video="video" />
          </section>
        </template>

        <header class="space-y-5 rounded-3xl border border-slate-200/90 bg-white p-8 shadow-sm sm:p-12" :class="{ 'text-center': !rolePage }">
          <div class="flex flex-wrap items-center gap-3" :class="rolePage ? 'justify-between' : 'justify-center'">
            <span class="inline-flex items-center gap-2 rounded-full border px-3.5 py-1 text-xs font-bold uppercase" :class="rolePage && activeRole === 'hoc-sinh' ? 'border-emerald-200 bg-emerald-50 text-emerald-700' : 'border-blue-200 bg-blue-50 text-blue-700'">
              {{ rolePage ? roleLabel : 'Trung tâm hướng dẫn' }}
            </span>
            <RouterLink v-if="rolePage" :to="`/huong-dan/${activeRole === 'hoc-sinh' ? 'giao-vien' : 'hoc-sinh'}`" class="rounded-xl bg-slate-100 px-3 py-1.5 text-xs font-semibold hover:bg-slate-200">
              Hướng dẫn {{ activeRole === 'hoc-sinh' ? 'Giáo viên' : 'Học sinh' }}
            </RouterLink>
          </div>
          <h1 class="text-3xl font-black leading-tight tracking-tight text-slate-900 sm:text-5xl">
            {{ rolePage ? `Hướng dẫn dành cho ${roleLabel}` : 'Trung tâm Hướng dẫn EasyConnect' }}
          </h1>
          <p class="max-w-3xl text-base text-slate-600 sm:text-lg" :class="{ 'mx-auto': !rolePage }">
            {{ rolePage ? `Tài liệu sử dụng EasyConnect theo từng bước dành cho ${roleLabel.toLowerCase()}.` : 'Hướng dẫn từng bước cho thầy cô và học sinh sử dụng EasyConnect.' }}
          </p>
          <div class="flex max-w-2xl items-center gap-2 pt-2" :class="{ 'mx-auto': !rolePage }">
            <label for="guide-search" class="sr-only">Tìm kiếm bài hướng dẫn</label>
            <input id="guide-search" v-model="keyword" type="search" class="min-h-[44px] min-w-0 flex-1 rounded-2xl border border-slate-200 bg-slate-50 px-4 text-sm" placeholder="Tìm kiếm bài hướng dẫn…" />
            <button v-if="keyword" type="button" class="min-h-[44px] rounded-xl px-3 text-sm font-semibold text-slate-700 hover:bg-slate-100" @click="keyword = ''">Xóa</button>
          </div>
          <template v-if="!rolePage">
            <RouterLink to="/huong-dan-cai-dat" class="mx-auto flex max-w-2xl flex-wrap items-center justify-between gap-2 rounded-2xl border border-blue-200 bg-gradient-to-r from-blue-50 via-indigo-50 to-emerald-50 p-4 text-left text-sm font-bold text-blue-700 hover:border-blue-400">
              Cài EasyConnect lên điện thoại <span aria-hidden="true">→</span>
            </RouterLink>
            <div class="flex flex-wrap justify-center gap-2 border-t border-slate-100 pt-4">
              <button v-for="role in roles" :key="role.key" :aria-pressed="activeRole === role.key" type="button" class="min-h-[44px] rounded-xl px-5 py-2.5 text-sm font-bold" :class="activeRole === role.key ? 'bg-blue-600 text-white' : 'bg-slate-100 text-slate-700'" @click="activeRole = role.key">
                {{ role.label }}
              </button>
            </div>
          </template>
        </header>

        <section aria-labelledby="guide-list-title" class="space-y-6">
          <div class="flex flex-wrap items-center justify-between gap-3">
            <h2 id="guide-list-title" class="text-xl font-bold text-slate-900">Chủ đề dành cho {{ roleLabel }}</h2>
            <p role="status" class="rounded-full bg-blue-50 px-2.5 py-0.5 text-xs font-semibold text-blue-700">{{ filteredGuides.length }} bài hướng dẫn</p>
            <RouterLink v-if="!rolePage" :to="`/huong-dan/${activeRole}`" class="text-sm font-semibold text-blue-600 hover:underline">Xem tất cả →</RouterLink>
          </div>
          <div v-if="!filteredGuides.length" class="space-y-3 rounded-3xl border border-slate-200 bg-white p-8 text-center">
            <p>Không tìm thấy bài hướng dẫn phù hợp với “{{ keyword }}”.</p>
            <button type="button" class="min-h-[44px] rounded-xl bg-slate-100 px-4 text-sm font-bold hover:bg-slate-200" @click="keyword = ''">Xóa từ khóa</button>
          </div>
          <div v-else class="grid grid-cols-1 gap-6 md:grid-cols-2 lg:grid-cols-3">
            <RouterLink
              v-for="guide in filteredGuides"
              :key="guide.slug"
              :to="`/huong-dan/${guide.role}/${guide.slug}`"
              class="group flex flex-col overflow-hidden rounded-3xl border border-slate-200/90 bg-white shadow-sm hover:border-blue-300 hover:shadow-md"
            >
              <div class="relative aspect-video overflow-hidden border-b border-slate-100 bg-slate-100">
                <img :src="guide.steps[0].image" alt="" class="h-full w-full object-cover object-top" loading="lazy" />
                <span class="absolute left-3 top-3 rounded-full px-2.5 py-1 text-[11px] font-black uppercase text-white" :class="guide.role === 'giao-vien' ? 'bg-blue-600/90' : 'bg-emerald-600/90'">{{ guide.roleLabel }}</span>
              </div>
              <div class="flex flex-1 flex-col gap-3 p-6">
                <span class="self-start rounded-md bg-slate-100 px-2 py-0.5 text-[11px] font-bold text-slate-600">{{ guide.badge }}</span>
                <h3 class="text-lg font-bold text-slate-900 group-hover:text-blue-700">{{ guide.title }}</h3>
                <p class="flex-1 text-sm leading-relaxed text-slate-600">{{ guide.description }}</p>
                <span class="text-sm font-bold text-blue-600">Xem hướng dẫn →</span>
              </div>
            </RouterLink>
          </div>
        </section>

        <section v-if="!rolePage" class="flex flex-col items-start justify-between gap-6 rounded-3xl bg-gradient-to-r from-blue-900 to-indigo-900 p-8 text-white shadow-xl sm:p-10 md:flex-row md:items-center">
          <div>
            <h2 class="text-xl font-bold">Bạn cần hỗ trợ thêm?</h2>
            <p class="mt-2 text-sm text-blue-100">Xem câu hỏi thường gặp hoặc liên hệ Trung tâm Hỗ trợ EasyConnect.</p>
          </div>
          <div class="flex flex-wrap gap-3">
            <RouterLink to="/faq" class="rounded-2xl bg-white/10 px-5 py-3 text-sm font-bold hover:bg-white/20">Hỏi đáp</RouterLink>
            <RouterLink to="/support" class="rounded-2xl bg-blue-500 px-5 py-3 text-sm font-bold hover:bg-blue-400">Liên hệ hỗ trợ</RouterLink>
          </div>
        </section>
      </div>
    </main>
  </div>
</template>

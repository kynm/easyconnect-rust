<script setup lang="ts">
import { computed, nextTick, ref, watch } from 'vue'
import { useRoute } from 'vue-router'
import GuideVideoEmbed from '../components/GuideVideoEmbed.vue'
import { GUIDE_ARTICLES, normalizeGuideRole, type GuideStep } from '../data/publicContent'

const route = useRoute()
const role = computed(() => normalizeGuideRole(route.params.role))
const roleArticles = computed(() => GUIDE_ARTICLES.filter(item => item.role === role.value))
const index = computed(() => roleArticles.value.findIndex(item => item.slug === route.params.slug))
const article = computed(() => roleArticles.value[index.value])
const previous = computed(() => roleArticles.value[index.value - 1])
const next = computed(() => roleArticles.value[index.value + 1])
const activeImage = ref<GuideStep>()
const imageDialog = ref<HTMLDialogElement>()

function articlePath(slug: string) {
  return `/huong-dan/${role.value}/${slug}`
}

async function openImage(step: GuideStep) {
  activeImage.value = step
  await nextTick()
  imageDialog.value?.showModal()
}

watch(() => route.path, () => {
  imageDialog.value?.close()
  activeImage.value = undefined
})
</script>

<template>
  <div class="ec-public-copy text-slate-700">
    <div class="border-b border-slate-200 bg-white py-3">
      <div class="mx-auto flex max-w-4xl flex-wrap items-center justify-between gap-2 px-4 text-xs text-slate-500 sm:px-6 lg:px-8">
        <nav aria-label="Đường dẫn" class="flex min-w-0 flex-wrap items-center gap-2">
          <RouterLink to="/" class="hover:text-blue-600">Trang chủ</RouterLink>
          <span aria-hidden="true">›</span>
          <RouterLink to="/huong-dan" class="hover:text-blue-600">Hướng dẫn</RouterLink>
          <span aria-hidden="true">›</span>
          <RouterLink :to="`/huong-dan/${role}`" class="hover:text-blue-600">{{ role === 'giao-vien' ? 'Giáo viên' : 'Học sinh' }}</RouterLink>
        </nav>
        <RouterLink :to="`/huong-dan/${role}`" class="font-bold text-blue-600 hover:underline">← Danh sách hướng dẫn</RouterLink>
      </div>
    </div>
    <main class="min-h-screen bg-slate-50 py-12">
      <div class="mx-auto max-w-4xl px-4 sm:px-6 lg:px-8">
        <section v-if="!article" class="space-y-4 rounded-3xl border border-slate-200 bg-white p-8 text-center">
          <h1 class="text-xl font-bold text-slate-900">Không tìm thấy bài hướng dẫn</h1>
          <RouterLink to="/huong-dan" class="font-semibold text-blue-600 hover:underline">Xem tất cả hướng dẫn</RouterLink>
        </section>
        <article v-else class="space-y-10">
          <header class="space-y-4 rounded-3xl border border-slate-200/90 bg-white p-8 shadow-sm sm:p-12">
            <div class="flex flex-wrap items-center gap-3 text-xs font-bold">
              <span class="rounded-full border px-3 py-1 uppercase" :class="role === 'giao-vien' ? 'border-blue-200 bg-blue-50 text-blue-700' : 'border-emerald-200 bg-emerald-50 text-emerald-700'">{{ article.roleLabel }}</span>
              <span class="rounded-full bg-slate-100 px-3 py-1 text-slate-600">{{ article.badge }}</span>
            </div>
            <h1 class="text-2xl font-black leading-tight tracking-tight text-slate-900 sm:text-4xl">{{ article.title }}</h1>
            <p class="text-base leading-relaxed text-slate-600 sm:text-lg">{{ article.description }}</p>
            <p v-if="article.intro" class="text-sm leading-relaxed sm:text-base">{{ article.intro }}</p>
            <p class="text-xs leading-relaxed text-slate-500">Ảnh và video minh họa từ phiên bản Laravel của EasyConnect.</p>
            <div v-if="article.quick_flow?.length" class="border-t border-slate-100 pt-4">
              <h2 class="mb-3 text-xs font-bold uppercase tracking-wider text-slate-500">Hướng dẫn nhanh</h2>
              <ol class="grid grid-cols-1 gap-2 sm:grid-cols-5">
                <li v-for="(label, number) in article.quick_flow" :key="label" class="flex items-center gap-2 rounded-xl border border-blue-100 bg-blue-50/60 px-3 py-2.5 text-xs font-bold">
                  <span aria-hidden="true" class="grid h-6 w-6 shrink-0 place-items-center rounded-full bg-blue-600 text-white">{{ number + 1 }}</span>
                  {{ label }}
                </li>
              </ol>
            </div>
            <p v-if="article.notice" class="rounded-2xl border border-amber-200 bg-amber-50 p-4 text-sm leading-relaxed text-amber-950">{{ article.notice }}</p>
            <nav class="border-t border-slate-100 pt-4" aria-label="Các bước">
              <h2 class="mb-2 text-xs font-bold uppercase tracking-wider text-slate-500">Quy trình thực hiện</h2>
              <ol class="flex flex-wrap gap-2">
                <li v-for="step in article.steps" :key="step.number">
                  <a :href="`#buoc-${step.number}`" class="inline-flex items-center gap-1.5 rounded-xl border border-slate-200 bg-slate-50 px-3 py-1.5 text-xs font-semibold hover:bg-blue-50 hover:text-blue-700">
                    <span class="grid h-4 w-4 shrink-0 place-items-center rounded-full bg-slate-200 text-[10px]">{{ step.number }}</span>
                    {{ step.title }}
                  </a>
                </li>
              </ol>
            </nav>
          </header>

          <section v-if="article.videos.length" id="video-huong-dan" class="space-y-8 rounded-3xl border border-slate-200 bg-white p-5 sm:p-8" aria-label="Video hướng dẫn">
            <GuideVideoEmbed v-for="video in article.videos" :key="video.id" :video="video" />
          </section>

          <section v-for="step in article.steps" :id="`buoc-${step.number}`" :key="step.number" class="scroll-mt-8 space-y-4 rounded-3xl border border-slate-200 bg-white p-5 shadow-sm sm:p-8">
            <div class="flex items-start gap-3">
              <span aria-hidden="true" class="grid h-9 w-9 shrink-0 place-items-center rounded-xl bg-blue-600 text-sm font-bold text-white">{{ step.number }}</span>
              <h2 class="self-center text-xl font-bold text-slate-900">{{ step.title }}</h2>
            </div>
            <p class="text-sm leading-relaxed text-slate-600 sm:text-base">{{ step.action }}</p>
            <ul v-if="step.details?.length" class="list-disc space-y-1 pl-5 text-sm leading-relaxed text-slate-600">
              <li v-for="detail in step.details" :key="detail">{{ detail }}</li>
            </ul>
            <figure>
              <button type="button" class="block w-full overflow-hidden rounded-2xl border border-slate-200 bg-slate-50" :aria-label="`Phóng to ảnh bước ${step.number}`" @click="openImage(step)">
                <img :src="step.image" :alt="step.caption" class="mx-auto max-h-[70vh] w-auto object-contain" loading="lazy" />
              </button>
              <figcaption class="mt-2 text-center text-xs text-slate-500">{{ step.caption }} · {{ step.viewport }}</figcaption>
            </figure>
          </section>

          <section v-if="article.notes?.length" class="rounded-3xl border border-blue-200 bg-blue-50 p-5 sm:p-8">
            <h2 class="mb-3 text-lg font-bold text-blue-900">Lưu ý</h2>
            <ul class="list-disc space-y-2 pl-5 text-sm leading-relaxed text-slate-700">
              <li v-for="note in article.notes" :key="note">{{ note }}</li>
            </ul>
          </section>

          <nav class="grid gap-3 sm:grid-cols-2" aria-label="Bài hướng dẫn liền kề">
            <RouterLink v-if="previous" :to="articlePath(previous.slug)" class="rounded-2xl border border-slate-200 bg-white p-4 text-sm font-semibold text-blue-700 hover:border-blue-300">← {{ previous.title }}</RouterLink>
            <RouterLink v-if="next" :to="articlePath(next.slug)" class="rounded-2xl border border-slate-200 bg-white p-4 text-right text-sm font-semibold text-blue-700 hover:border-blue-300 sm:col-start-2">{{ next.title }} →</RouterLink>
          </nav>
        </article>
      </div>
    </main>

    <dialog ref="imageDialog" aria-label="Ảnh minh họa hướng dẫn" class="guide-image rounded-2xl bg-slate-900 p-3 text-white">
      <div v-if="activeImage" class="space-y-3">
        <button type="button" autofocus class="ml-auto block min-h-[44px] rounded-xl bg-white/10 px-4 text-sm font-semibold hover:bg-white/20" @click="imageDialog?.close()">Đóng (Esc)</button>
        <img :src="activeImage.image" :alt="activeImage.caption" class="mx-auto max-h-[70vh] max-w-full rounded-xl object-contain" />
        <p class="text-center text-xs">{{ activeImage.caption }}</p>
      </div>
    </dialog>
  </div>
</template>

<style scoped>
.guide-image { max-width: min(96vw, 64rem); }
.guide-image::backdrop { background: rgb(2 6 23 / 90%); }
</style>

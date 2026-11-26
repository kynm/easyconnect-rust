<script setup lang="ts">
import { onMounted, ref } from 'vue'
import { useRoute } from 'vue-router'
import { apiRequest, type ClassItem } from '../services/api'

interface FeedPost {
  public_id: string
  author_name: string
  content: string
  is_pinned: boolean
}

interface RoadmapPhase {
  public_id: string
  title: string
  is_completed: boolean
  note: string | null
}

const route = useRoute()
const classPublicId = String(route.params.publicId || '')
const activeTab = ref<'feed' | 'roadmap'>('feed')
const classroom = ref<ClassItem | null>(null)
const posts = ref<FeedPost[]>([])
const phases = ref<RoadmapPhase[]>([])
const newPost = ref('')
const posting = ref(false)

onMounted(async () => {
  classroom.value = await apiRequest<ClassItem>(`/api/v1/classes/${encodeURIComponent(classPublicId)}`)
  posts.value = await apiRequest<FeedPost[]>(`/api/v1/classes/${encodeURIComponent(classPublicId)}/feed`)
  phases.value = await apiRequest<RoadmapPhase[]>(`/api/v1/classes/${encodeURIComponent(classPublicId)}/roadmap`)
})

async function submitPost() {
  if (!newPost.value.trim()) return
  posting.value = true
  try {
    const created = await apiRequest<FeedPost>(
      `/api/v1/classes/${encodeURIComponent(classPublicId)}/feed`,
      { method: 'POST', body: JSON.stringify({ content: newPost.value }) }
    )
    posts.value.unshift(created)
    newPost.value = ''
  } finally {
    posting.value = false
  }
}
</script>

<template>
  <div class="min-h-screen bg-slate-50 px-4 py-6">
    <div class="mx-auto max-w-5xl">
      <div v-if="classroom" class="ec-banner-gradient mb-6 rounded-2xl p-6">
        <div class="flex flex-wrap items-center justify-between gap-3">
          <div>
            <h1 class="text-xl font-extrabold text-slate-900 sm:text-2xl">{{ classroom.name }}</h1>
            <p class="mt-1 text-sm text-slate-600">
              Mã lớp: <strong class="font-mono text-blue-700">{{ classroom.class_code }}</strong>
              · Vai trò: {{ classroom.member_role }}
            </p>
          </div>
          <router-link
            to="/teacher/dashboard"
            class="inline-flex min-h-[44px] items-center rounded-xl border border-slate-200 bg-white px-4 text-sm font-semibold text-slate-700"
          >
            ← Quay lại
          </router-link>
        </div>
      </div>

      <div class="mb-4 flex gap-2 overflow-x-auto">
        <button
          type="button"
          class="min-h-[44px] shrink-0 rounded-xl px-4 text-sm font-semibold"
          :class="activeTab === 'feed' ? 'bg-blue-600 text-white' : 'border border-slate-200 bg-white text-slate-700'"
          @click="activeTab = 'feed'"
        >
          Bảng tin ({{ posts.length }})
        </button>
        <button
          type="button"
          class="min-h-[44px] shrink-0 rounded-xl px-4 text-sm font-semibold"
          :class="activeTab === 'roadmap' ? 'bg-blue-600 text-white' : 'border border-slate-200 bg-white text-slate-700'"
          @click="activeTab = 'roadmap'"
        >
          Lộ trình ({{ phases.length }})
        </button>
      </div>

      <section v-if="activeTab === 'feed'" class="space-y-4">
        <form class="rounded-2xl border border-slate-200 bg-white p-4 shadow-sm" @submit.prevent="submitPost">
          <textarea
            v-model="newPost"
            rows="3"
            placeholder="Đăng thông báo hoặc trao đổi với lớp..."
            class="w-full rounded-xl border border-slate-300 p-3 text-sm focus:border-blue-600 focus:outline-none"
          />
          <div class="mt-2 flex justify-end">
            <button
              type="submit"
              :disabled="posting"
              class="min-h-[44px] rounded-xl bg-blue-600 px-5 text-sm font-semibold text-white hover:bg-blue-700 disabled:opacity-60"
            >
              {{ posting ? 'Đang đăng...' : 'Đăng bài' }}
            </button>
          </div>
        </form>

        <article
          v-for="p in posts"
          :key="p.public_id"
          class="rounded-2xl border border-slate-200 bg-white p-5 shadow-sm"
        >
          <p class="text-sm font-bold text-slate-900">{{ p.author_name }}</p>
          <p class="mt-2 whitespace-pre-wrap text-sm text-slate-700">{{ p.content }}</p>
        </article>
      </section>

      <section v-else class="space-y-3">
        <div
          v-for="phase in phases"
          :key="phase.public_id"
          class="rounded-2xl border border-slate-200 bg-white p-5 shadow-sm"
        >
          <div class="flex items-center justify-between">
            <h2 class="font-bold text-slate-900">{{ phase.title }}</h2>
            <span
              class="rounded-full px-3 py-1 text-xs font-semibold"
              :class="phase.is_completed ? 'bg-emerald-50 text-emerald-700' : 'bg-slate-100 text-slate-600'"
            >
              {{ phase.is_completed ? 'Hoàn thành' : 'Đang triển khai' }}
            </span>
          </div>
          <p v-if="phase.note" class="mt-2 whitespace-pre-wrap text-sm text-slate-600">{{ phase.note }}</p>
        </div>
      </section>
    </div>
  </div>
</template>

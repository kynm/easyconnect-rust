<script setup lang="ts">
import { onMounted, ref } from 'vue'
import { useRouter } from 'vue-router'
import { useAuthStore } from '../stores/auth'
import { apiRequest, type ClassItem } from '../services/api'

const auth = useAuthStore()
const router = useRouter()
const classes = ref<ClassItem[]>([])
const loading = ref(true)

onMounted(async () => {
  if (!auth.loaded) {
    await auth.fetchSession()
  }
  if (!auth.user) {
    await router.replace('/login')
    return
  }
  try {
    classes.value = await apiRequest<ClassItem[]>('/api/v1/classes')
  } finally {
    loading.value = false
  }
})

async function onLogout() {
  await auth.logout()
  await router.push('/login')
}
</script>

<template>
  <div class="min-h-screen bg-slate-50 pb-20 lg:pb-8">
    <header class="sticky top-0 z-30 border-b border-slate-200 bg-white">
      <div class="mx-auto flex h-14 max-w-6xl items-center justify-between gap-2 px-4 sm:h-16">
        <div class="flex shrink-0 items-center gap-2">
          <img src="/images/logo-ui.webp" alt="EasyConnect" class="h-8 w-auto" />
          <span class="font-bold text-slate-900">EasyConnect</span>
        </div>
        <div class="flex min-w-0 items-center gap-2 sm:gap-3">
          <span class="truncate text-sm font-medium text-slate-700">{{ auth.user?.name }}</span>
          <button
            type="button"
            class="min-h-[44px] shrink-0 whitespace-nowrap rounded-lg border border-slate-200 px-3 text-xs font-semibold text-slate-700 hover:bg-slate-100"
            @click="onLogout"
          >
            Đăng xuất
          </button>
        </div>
      </div>
    </header>

    <main class="mx-auto max-w-6xl px-4 py-6">
      <div class="ec-banner-gradient mb-6 rounded-2xl p-5">
        <h1 class="text-lg font-bold text-slate-900 sm:text-xl">
          Xin chào, {{ auth.user?.name }}
        </h1>
        <p class="mt-1 text-sm text-slate-600">
          Không gian hiện tại:
          <strong class="uppercase">{{ auth.user?.active_workspace_role || 'user' }}</strong>
        </p>
      </div>

      <section>
        <h2 class="mb-3 text-base font-bold text-slate-900">Lớp học của tôi</h2>
        <div v-if="loading" class="text-sm text-slate-500">Đang tải danh sách lớp học...</div>
        <div v-else-if="classes.length === 0" class="rounded-2xl border border-slate-200 bg-white p-6 text-sm text-slate-500">
          Chưa có lớp học nào.
        </div>
        <div v-else class="grid grid-cols-1 gap-4 sm:grid-cols-2 lg:grid-cols-3">
          <article
            v-for="cls in classes"
            :key="cls.public_id"
            class="rounded-2xl border border-slate-200 bg-white p-5 shadow-sm"
          >
            <div class="flex items-start justify-between gap-2">
              <h3 class="font-bold text-slate-900">{{ cls.name }}</h3>
              <span class="rounded-md bg-blue-50 px-2 py-0.5 font-mono text-xs font-semibold text-blue-700">
                {{ cls.class_code }}
              </span>
            </div>
            <p class="mt-2 text-xs text-slate-500">
              {{ cls.subject || 'Chưa gắn môn' }} · Vai trò: {{ cls.member_role }}
            </p>
          </article>
        </div>
      </section>
    </main>
  </div>
</template>

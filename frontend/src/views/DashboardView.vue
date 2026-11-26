<script setup lang="ts">
import { computed, onMounted, ref } from 'vue'
import { useRouter } from 'vue-router'
import AppShell from '../components/AppShell.vue'
import { useAuthStore } from '../stores/auth'
import { apiRequest, type ClassItem } from '../services/api'

interface DashboardPayload {
  role: string
  standalone: boolean
  stats: Record<string, number>
}

const auth = useAuthStore()
const router = useRouter()
const classes = ref<ClassItem[]>([])
const dash = ref<DashboardPayload | null>(null)
const loading = ref(true)

const isTeacher = computed(() => auth.user?.active_workspace_role === 'teacher')

onMounted(async () => {
  if (!auth.loaded) await auth.fetchSession()
  if (!auth.user) {
    await router.replace('/login')
    return
  }
  try {
    const [clsList, dashRes] = await Promise.all([
      apiRequest<ClassItem[]>('/api/v1/classes'),
      apiRequest<DashboardPayload>('/api/v1/dashboard')
    ])
    classes.value = clsList
    dash.value = dashRes
  } finally {
    loading.value = false
  }
})
</script>

<template>
  <AppShell>
    <div class="space-y-6">
      <div class="ec-banner-gradient flex flex-wrap items-center justify-between gap-4 rounded-2xl p-6">
        <div>
          <h1 class="text-xl font-extrabold text-slate-900 sm:text-2xl">
            Xin chào, {{ auth.user?.name }}
          </h1>
          <p class="mt-1 text-sm text-slate-600">
            Không gian {{ isTeacher ? 'Giáo viên' : 'Học sinh' }} độc lập · EasyConnect Runtime Rust
          </p>
        </div>
        <div class="flex flex-wrap gap-2">
          <router-link
            v-if="isTeacher"
            to="/teacher/classes"
            class="inline-flex min-h-[44px] items-center rounded-xl bg-blue-600 px-4 text-sm font-semibold text-white hover:bg-blue-700"
          >
            Quản lý lớp học
          </router-link>
          <router-link
            v-else
            to="/student/join-class"
            class="inline-flex min-h-[44px] items-center rounded-xl bg-blue-600 px-4 text-sm font-semibold text-white hover:bg-blue-700"
          >
            + Tham gia lớp học
          </router-link>
        </div>
      </div>

      <div v-if="dash" class="grid grid-cols-2 gap-4 lg:grid-cols-4">
        <div v-for="(val, key) in dash.stats" :key="key" class="rounded-2xl border border-slate-200 bg-white p-5 shadow-sm">
          <p class="text-xs font-semibold uppercase text-slate-500">{{ key.replaceAll('_', ' ') }}</p>
          <p class="mt-2 text-2xl font-extrabold text-blue-600">{{ val }}</p>
        </div>
      </div>

      <section>
        <div class="mb-3 flex items-center justify-between">
          <h2 class="text-base font-bold text-slate-900">Lớp học của tôi</h2>
          <router-link v-if="!isTeacher" to="/student/account" class="text-xs font-semibold text-blue-600 hover:underline">
            Xem lịch sử kết quả →
          </router-link>
        </div>
        <div v-if="loading" class="text-sm text-slate-500">Đang tải danh sách lớp học...</div>
        <div v-else-if="classes.length === 0" class="rounded-2xl border border-slate-200 bg-white p-6 text-sm text-slate-500">
          Chưa có lớp học nào.
        </div>
        <div v-else class="grid grid-cols-1 gap-4 sm:grid-cols-2 lg:grid-cols-3">
          <router-link
            v-for="cls in classes"
            :key="cls.public_id"
            :to="isTeacher ? `/teacher/classes/${cls.public_id}` : `/student/classes/${cls.public_id}`"
            class="block rounded-2xl border border-slate-200 bg-white p-5 shadow-sm transition hover:border-blue-300 hover:shadow"
          >
            <div class="flex items-start justify-between gap-2">
              <h3 class="font-bold text-slate-900">{{ cls.name }}</h3>
              <span class="rounded-md bg-blue-50 px-2 py-0.5 font-mono text-xs font-semibold text-blue-700">
                {{ cls.class_code }}
              </span>
            </div>
            <p class="mt-2 text-xs text-slate-500">
              {{ cls.subject || 'Chưa gắn môn' }} · {{ cls.status }} · {{ cls.member_role }}
            </p>
          </router-link>
        </div>
      </section>
    </div>
  </AppShell>
</template>

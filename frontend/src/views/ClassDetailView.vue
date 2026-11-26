<script setup lang="ts">
import { computed, onMounted, ref } from 'vue'
import { useRoute } from 'vue-router'
import AppShell from '../components/AppShell.vue'
import ClassGradebook from '../components/ClassGradebook.vue'
import { useAuthStore } from '../stores/auth'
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

interface StudentComment {
  public_id: string
  student_name: string
  period_key: string
  comment: string | null
  teacher_name: string
}

interface MemberItem {
  user_public_id: string
  name: string
  role: string
  status: string
}

interface JoinReqItem {
  public_id: string
  user_name: string
  user_email: string | null
  status: string
}

interface QuizAssignItem {
  public_id: string
  quiz_public_id: string
  quiz_title: string
  duration_minutes: number
  attempt_limit: number
  attempts_used: number
}

const route = useRoute()
const auth = useAuthStore()
const classPublicId = String(route.params.publicId || '')

const isTeacher = computed(() => auth.user?.active_workspace_role === 'teacher')
const activeTab = ref<'feed' | 'lessons' | 'resources' | 'quizzes' | 'roadmap' | 'comments' | 'manage' | 'gradebook'>('feed')

const classroom = ref<ClassItem | null>(null)
const posts = ref<FeedPost[]>([])
const phases = ref<RoadmapPhase[]>([])
const materials = ref<{ lessons: any[]; resources: any[] }>({ lessons: [], resources: [] })
const quizAssignments = ref<QuizAssignItem[]>([])
const comments = ref<StudentComment[]>([])
const members = ref<MemberItem[]>([])
const joinRequests = ref<JoinReqItem[]>([])
const inviteToken = ref<string | null>(null)
const inviteMode = ref('REQUIRE_APPROVAL')
const managing = ref(false)

const newPost = ref('')
const posting = ref(false)
const commentForm = ref({ student_public_id: '', comment: '', period_key: '2026-11' })
const error = ref<string | null>(null)

async function loadAll() {
  if (!auth.loaded) await auth.fetchSession()
  classroom.value = await apiRequest<ClassItem>(`/api/v1/classes/${encodeURIComponent(classPublicId)}`)
  const [f, r, m, qa, cmts] = await Promise.all([
    apiRequest<FeedPost[]>(`/api/v1/classes/${encodeURIComponent(classPublicId)}/feed`).catch(() => []),
    apiRequest<RoadmapPhase[]>(`/api/v1/classes/${encodeURIComponent(classPublicId)}/roadmap`).catch(() => []),
    apiRequest<{ lessons: any[]; resources: any[] }>(`/api/v1/classes/${encodeURIComponent(classPublicId)}/materials`).catch(() => ({ lessons: [], resources: [] })),
    apiRequest<QuizAssignItem[]>(`/api/v1/quiz-assignments?class_public_id=${encodeURIComponent(classPublicId)}`).catch(() => []),
    apiRequest<StudentComment[]>(`/api/v1/classes/${encodeURIComponent(classPublicId)}/comments`).catch(() => [])
  ])
  posts.value = f
  phases.value = r
  materials.value = m
  quizAssignments.value = qa
  comments.value = cmts

  if (isTeacher.value) {
    const [mem, reqs, inv] = await Promise.all([
      apiRequest<MemberItem[]>(`/api/v1/classes/${encodeURIComponent(classPublicId)}/members`).catch(() => []),
      apiRequest<JoinReqItem[]>(`/api/v1/classes/${encodeURIComponent(classPublicId)}/join-requests`).catch(() => []),
      apiRequest<{ invitation: { token: string } | null }>(`/api/v1/classes/${encodeURIComponent(classPublicId)}/invite`).catch(() => ({ invitation: null }))
    ])
    members.value = mem
    joinRequests.value = reqs
    inviteToken.value = inv.invitation?.token || null
  }
}

onMounted(loadAll)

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
  } catch (e: unknown) {
    error.value = e instanceof Error ? e.message : 'Không đăng được bài.'
  } finally {
    posting.value = false
  }
}

async function submitComment() {
  if (!commentForm.value.student_public_id || !commentForm.value.comment.trim()) return
  await apiRequest(`/api/v1/classes/${encodeURIComponent(classPublicId)}/comments`, {
    method: 'POST',
    body: JSON.stringify(commentForm.value)
  })
  commentForm.value.comment = ''
  comments.value = await apiRequest<StudentComment[]>(`/api/v1/classes/${encodeURIComponent(classPublicId)}/comments`)
}

async function regenInvite() {
  managing.value = true
  error.value = null
  try {
    const res = await apiRequest<{ token: string }>(
      `/api/v1/classes/${encodeURIComponent(classPublicId)}/invite/regenerate`,
      { method: 'POST', body: JSON.stringify({ approval_mode: inviteMode.value }) }
    )
    inviteToken.value = res.token
  } catch (e) {
    error.value = e instanceof Error ? e.message : 'Không thể tạo liên kết mời.'
  } finally {
    managing.value = false
  }
}

async function handleJoinReq(reqPub: string, action: 'approve' | 'reject') {
  managing.value = true
  error.value = null
  try {
    await apiRequest(`/api/v1/classes/${encodeURIComponent(classPublicId)}/join-requests/${encodeURIComponent(reqPub)}/${action}`, {
      method: 'POST',
      body: '{}'
    })
    const [requests, roster] = await Promise.all([
      apiRequest<JoinReqItem[]>(`/api/v1/classes/${encodeURIComponent(classPublicId)}/join-requests`),
      apiRequest<MemberItem[]>(`/api/v1/classes/${encodeURIComponent(classPublicId)}/members`)
    ])
    joinRequests.value = requests
    members.value = roster
  } catch (e) {
    error.value = e instanceof Error ? e.message : 'Không thể xử lý yêu cầu tham gia.'
  } finally {
    managing.value = false
  }
}
</script>

<template>
  <AppShell>
    <div class="space-y-6">
      <div v-if="classroom" class="ec-banner-gradient flex flex-wrap items-center justify-between gap-3 rounded-2xl p-6">
        <div>
          <h1 class="text-xl font-extrabold text-slate-900 sm:text-2xl">{{ classroom.name }}</h1>
          <p class="mt-1 text-sm text-slate-600">
            Mã lớp: <strong class="font-mono text-blue-700">{{ classroom.class_code }}</strong> · Vai trò: {{ classroom.member_role }}
          </p>
        </div>
        <router-link :to="isTeacher ? '/teacher/classes' : '/student/dashboard'" class="inline-flex min-h-[44px] items-center rounded-xl border border-slate-200 bg-white px-4 text-sm font-semibold text-slate-700">
          ← Danh sách lớp
        </router-link>
      </div>

      <div v-if="error" class="rounded-xl border border-red-200 bg-red-50 p-3 text-sm text-red-700">{{ error }}</div>

      <div class="flex gap-2 overflow-x-auto pb-1">
        <button type="button" class="min-h-[44px] shrink-0 rounded-xl px-4 text-sm font-semibold" :class="activeTab === 'feed' ? 'bg-blue-600 text-white' : 'border border-slate-200 bg-white text-slate-700'" @click="activeTab = 'feed'">
          Bảng tin ({{ posts.length }})
        </button>
        <button type="button" class="min-h-[44px] shrink-0 rounded-xl px-4 text-sm font-semibold" :class="activeTab === 'lessons' ? 'bg-blue-600 text-white' : 'border border-slate-200 bg-white text-slate-700'" @click="activeTab = 'lessons'">
          Bài giảng ({{ materials.lessons.length }})
        </button>
        <button type="button" class="min-h-[44px] shrink-0 rounded-xl px-4 text-sm font-semibold" :class="activeTab === 'resources' ? 'bg-blue-600 text-white' : 'border border-slate-200 bg-white text-slate-700'" @click="activeTab = 'resources'">
          Tài liệu ({{ materials.resources.length }})
        </button>
        <button type="button" class="min-h-[44px] shrink-0 rounded-xl px-4 text-sm font-semibold" :class="activeTab === 'quizzes' ? 'bg-blue-600 text-white' : 'border border-slate-200 bg-white text-slate-700'" @click="activeTab = 'quizzes'">
          Kiểm tra ({{ quizAssignments.length }})
        </button>
        <button type="button" class="min-h-[44px] shrink-0 rounded-xl px-4 text-sm font-semibold" :class="activeTab === 'roadmap' ? 'bg-blue-600 text-white' : 'border border-slate-200 bg-white text-slate-700'" @click="activeTab = 'roadmap'">
          Lộ trình ({{ phases.length }})
        </button>
        <button type="button" class="min-h-[44px] shrink-0 rounded-xl px-4 text-sm font-semibold" :class="activeTab === 'comments' ? 'bg-blue-600 text-white' : 'border border-slate-200 bg-white text-slate-700'" @click="activeTab = 'comments'">
          Nhận xét ({{ comments.length }})
        </button>
        <button v-if="isTeacher" type="button" class="min-h-[44px] shrink-0 rounded-xl px-4 text-sm font-semibold" :class="activeTab === 'manage' ? 'bg-blue-600 text-white' : 'border border-slate-200 bg-white text-slate-700'" @click="activeTab = 'manage'">
          Thành viên &amp; Mời lớp ({{ members.length }})
        </button>
        <button v-if="isTeacher" type="button" class="min-h-[44px] shrink-0 rounded-xl px-4 text-sm font-semibold" :class="activeTab === 'gradebook' ? 'bg-blue-600 text-white' : 'border border-slate-200 bg-white text-slate-700'" @click="activeTab = 'gradebook'">
          Bảng điểm
        </button>
      </div>

      <!-- Feed -->
      <section v-if="activeTab === 'feed'" class="space-y-4">
        <form class="rounded-2xl border border-slate-200 bg-white p-4 shadow-sm" @submit.prevent="submitPost">
          <textarea v-model="newPost" rows="3" placeholder="Đăng thông báo hoặc trao đổi với lớp..." class="w-full rounded-xl border border-slate-300 p-3 text-sm" />
          <div class="mt-2 flex justify-end">
            <button type="submit" :disabled="posting" class="min-h-[44px] rounded-xl bg-blue-600 px-5 text-sm font-semibold text-white hover:bg-blue-700">
              {{ posting ? 'Đang đăng...' : 'Đăng bài' }}
            </button>
          </div>
        </form>
        <article v-for="p in posts" :key="p.public_id" class="rounded-2xl border border-slate-200 bg-white p-5 shadow-sm">
          <div class="flex items-center justify-between text-xs text-slate-500">
            <strong class="text-slate-900">{{ p.author_name }}</strong>
            <span v-if="p.is_pinned" class="rounded bg-amber-100 px-2 py-0.5 text-amber-700">Đã ghim</span>
          </div>
          <p class="mt-2 whitespace-pre-wrap text-sm text-slate-700">{{ p.content }}</p>
        </article>
      </section>

      <!-- Materials -->
      <section v-else-if="activeTab === 'lessons' || activeTab === 'resources'">
        <div v-if="activeTab === 'lessons'" class="rounded-2xl border border-slate-200 bg-white p-5 shadow-sm">
          <h2 class="mb-3 text-base font-bold text-slate-900">Bài giảng đã xuất bản</h2>
          <div v-if="materials.lessons.length === 0" class="text-sm text-slate-500">Chưa có bài giảng nào.</div>
          <ul v-else class="space-y-2">
            <li v-for="l in materials.lessons" :key="l.public_id" class="rounded-xl border border-slate-100 p-3">
              <p class="font-semibold text-slate-900">{{ l.title }}</p>
              <p class="text-xs text-slate-500">{{ l.topic || l.lesson_type }}</p>
            </li>
          </ul>
        </div>
        <div v-else class="rounded-2xl border border-slate-200 bg-white p-5 shadow-sm">
          <h2 class="mb-3 text-base font-bold text-slate-900">Tài liệu đính kèm</h2>
          <div v-if="materials.resources.length === 0" class="text-sm text-slate-500">Chưa có tài liệu nào.</div>
          <ul v-else class="space-y-2">
            <li v-for="r in materials.resources" :key="r.public_id" class="flex items-center justify-between rounded-xl border border-slate-100 p-3">
              <div>
                <p class="font-semibold text-slate-900">{{ r.title }}</p>
                <p class="text-xs text-slate-500">{{ r.file_name }}</p>
              </div>
              <a v-if="r.file_public_id" :href="`/api/v1/files/${r.file_public_id}/download`" class="rounded-lg bg-blue-50 px-3 py-1.5 text-xs font-semibold text-blue-700">
                Tải xuống
              </a>
            </li>
          </ul>
        </div>
      </section>

      <ClassGradebook v-else-if="activeTab === 'gradebook' && isTeacher" :class-id="classPublicId" />

      <!-- Quizzes -->
      <section v-else-if="activeTab === 'quizzes'" class="space-y-3">
        <div v-if="quizAssignments.length === 0" class="rounded-2xl border border-slate-200 bg-white p-6 text-sm text-slate-500">Lớp chưa có bài kiểm tra nào.</div>
        <article v-for="qa in quizAssignments" :key="qa.public_id" class="flex flex-wrap items-center justify-between gap-3 rounded-2xl border border-slate-200 bg-white p-5 shadow-sm">
          <div>
            <h3 class="font-bold text-slate-900">{{ qa.quiz_title }}</h3>
            <p class="mt-1 text-xs text-slate-500">Thời gian: {{ qa.duration_minutes }} phút · Giới hạn lượt: {{ qa.attempt_limit }}</p>
          </div>
          <router-link v-if="isTeacher" :to="`/teacher/quizzes/${qa.quiz_public_id}/analytics`" class="inline-flex min-h-[44px] items-center rounded-xl border border-blue-600 px-4 text-sm font-semibold text-blue-600">
            Xem phổ điểm
          </router-link>
          <router-link v-else :to="`/student/quiz/${qa.public_id}`" class="inline-flex min-h-[44px] items-center rounded-xl bg-blue-600 px-4 text-sm font-semibold text-white">
            Làm bài thi
          </router-link>
        </article>
      </section>

      <!-- Roadmap -->
      <section v-else-if="activeTab === 'roadmap'" class="space-y-3">
        <div v-if="phases.length === 0" class="rounded-2xl border border-slate-200 bg-white p-6 text-sm text-slate-500">Chưa có lộ trình học tập.</div>
        <div v-for="ph in phases" :key="ph.public_id" class="flex items-center justify-between rounded-2xl border border-slate-200 bg-white p-5 shadow-sm">
          <div>
            <h3 class="font-bold text-slate-900">{{ ph.title }}</h3>
            <p v-if="ph.note" class="mt-1 text-xs text-slate-500">{{ ph.note }}</p>
          </div>
          <span class="rounded-lg px-3 py-1 text-xs font-bold" :class="ph.is_completed ? 'bg-emerald-50 text-emerald-700' : 'bg-slate-100 text-slate-600'">
            {{ ph.is_completed ? 'Hoàn thành' : 'Đang học' }}
          </span>
        </div>
      </section>

      <!-- Comments -->
      <section v-else-if="activeTab === 'comments'" class="space-y-4">
        <form v-if="isTeacher" class="grid grid-cols-1 gap-3 rounded-2xl border border-slate-200 bg-white p-5 shadow-sm sm:grid-cols-3" @submit.prevent="submitComment">
          <select v-model="commentForm.student_public_id" required class="min-h-[44px] rounded-xl border border-slate-300 px-3 text-sm">
            <option value="">Chọn học sinh...</option>
            <option v-for="m in members.filter((x) => x.role === 'STUDENT')" :key="m.user_public_id" :value="m.user_public_id">{{ m.name }}</option>
          </select>
          <input v-model="commentForm.period_key" type="text" placeholder="Kỳ (VD: 2026-11)" class="min-h-[44px] rounded-xl border border-slate-300 px-3 text-sm" />
          <button type="submit" class="min-h-[44px] rounded-xl bg-blue-600 px-4 text-sm font-semibold text-white">Gửi nhận xét</button>
          <textarea v-model="commentForm.comment" rows="2" required placeholder="Nội dung nhận xét tiến độ học sinh..." class="sm:col-span-3 rounded-xl border border-slate-300 p-3 text-sm" />
        </form>

        <div v-for="c in comments" :key="c.public_id" class="rounded-2xl border border-slate-200 bg-white p-5 shadow-sm">
          <p class="text-sm font-bold text-slate-900">{{ c.student_name }} <span class="font-normal text-slate-500">· Kỳ {{ c.period_key }}</span></p>
          <p class="mt-1 text-sm text-slate-700">{{ c.comment }}</p>
        </div>
      </section>

      <!-- Teacher Members & Invite -->
      <section v-else-if="activeTab === 'manage' && isTeacher" class="space-y-6">
        <div class="rounded-2xl border border-slate-200 bg-white p-5 shadow-sm">
          <div class="flex flex-wrap items-center justify-between gap-3">
            <div>
              <h2 class="font-bold text-slate-900">Liên kết mời lớp học (/j/...)</h2>
              <p v-if="inviteToken" class="mt-1 break-all font-mono text-xs text-blue-700">/j/{{ inviteToken }}</p>
              <p v-else class="mt-1 text-xs text-slate-500">Chưa tạo liên kết mời chủ động.</p>
            </div>
            <div class="flex flex-wrap items-center gap-2">
              <select v-model="inviteMode" aria-label="Chế độ duyệt liên kết mời" class="min-h-[44px] rounded-lg border px-2 text-sm">
                <option value="REQUIRE_APPROVAL">Giáo viên duyệt</option>
                <option value="AUTO_APPROVE">Tự động duyệt</option>
              </select>
              <button type="button" :disabled="managing" class="min-h-[44px] rounded-xl bg-blue-600 px-4 text-xs font-semibold text-white" @click="regenInvite">
                Tạo / Xoay vòng link mời
              </button>
            </div>
          </div>
        </div>

        <div v-if="joinRequests.length > 0" class="rounded-2xl border border-slate-200 bg-white p-5 shadow-sm">
          <h2 class="mb-3 font-bold text-slate-900">Yêu cầu tham gia ({{ joinRequests.filter((r) => r.status === 'PENDING').length }} chờ duyệt)</h2>
          <div v-for="r in joinRequests" :key="r.public_id" class="flex flex-wrap items-center justify-between gap-2 border-t border-slate-100 py-2.5 text-sm">
            <span>{{ r.user_name }} <span class="text-xs text-slate-500">({{ r.status }})</span></span>
            <div v-if="r.status === 'PENDING'" class="flex gap-2">
              <button type="button" :disabled="managing" class="min-h-[44px] rounded-lg bg-emerald-600 px-3 py-1 text-xs font-semibold text-white" @click="handleJoinReq(r.public_id, 'approve')">Duyệt</button>
              <button type="button" :disabled="managing" class="min-h-[44px] rounded-lg bg-red-600 px-3 py-1 text-xs font-semibold text-white" @click="handleJoinReq(r.public_id, 'reject')">Từ chối</button>
            </div>
          </div>
        </div>

        <div class="rounded-2xl border border-slate-200 bg-white p-5 shadow-sm">
          <h2 class="mb-3 font-bold text-slate-900">Thành viên lớp ({{ members.length }})</h2>
          <div class="divide-y divide-slate-100 text-sm">
            <div v-for="m in members" :key="m.user_public_id" class="flex items-center justify-between py-2">
              <span class="font-medium text-slate-900">{{ m.name }}</span>
              <span class="rounded bg-slate-100 px-2 py-0.5 text-xs font-semibold text-slate-700">{{ m.role }} · {{ m.status }}</span>
            </div>
          </div>
        </div>
      </section>
    </div>
  </AppShell>
</template>

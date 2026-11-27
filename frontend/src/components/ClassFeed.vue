<script setup lang="ts">
import { onMounted, ref } from 'vue'
import { apiRequest, apiResponse } from '../services/api'

interface FeedPost {
  public_id: string
  author_name: string
  author_type: string
  content: string
  is_pinned: boolean
  is_hidden: boolean
  created_at: string | null
  can_edit: boolean
  can_delete: boolean
  can_pin: boolean
  can_hide: boolean
}

interface FeedMeta {
  current_page: number
  last_page: number
  total: number
  allow_student_posts: boolean
  can_post: boolean
  can_manage_posting: boolean
}

const props = defineProps<{ endpoint: string }>()
const posts = ref<FeedPost[]>([])
const meta = ref<FeedMeta>()
const loading = ref(true)
const saving = ref(false)
const readError = ref('')
const writeError = ref('')
const notice = ref('')
const draft = ref('')
const menuPost = ref('')
const editingPost = ref('')
const editedText = ref('')
const pendingDelete = ref<FeedPost>()
const confirmDelete = ref<HTMLDialogElement>()
const dateFormat = new Intl.DateTimeFormat('vi-VN', { dateStyle: 'short', timeStyle: 'short' })

async function load(page = meta.value?.current_page ?? 1) {
  loading.value = true
  readError.value = ''
  try {
    const response = await apiResponse<FeedPost[], FeedMeta>(`${props.endpoint}?page=${page}&per_page=20`, { cache: 'no-store' })
    posts.value = response.data
    meta.value = response.meta
    menuPost.value = ''
  } catch (cause) {
    readError.value = cause instanceof Error ? cause.message : 'Không thể tải bảng tin.'
  } finally {
    loading.value = false
  }
}

onMounted(() => load())

function validContent(value: string) {
  const length = Array.from(value.trim()).length
  return length >= 2 && length <= 3000
}

async function save(
  url: string,
  method: 'POST' | 'PATCH' | 'DELETE',
  payload: object | undefined,
  success: string,
  onSuccess?: () => void,
) {
  if (saving.value || loading.value) return
  saving.value = true
  writeError.value = ''
  notice.value = ''
  try {
    await apiRequest(url, { method, body: JSON.stringify(payload) })
    notice.value = success
    onSuccess?.()
    await load(method === 'POST' ? 1 : undefined)
  } catch (cause) {
    writeError.value = cause instanceof Error ? cause.message : 'Không thể lưu thay đổi.'
  } finally {
    saving.value = false
  }
}

function postUrl(post: FeedPost) {
  return `${props.endpoint}/${encodeURIComponent(post.public_id)}`
}
</script>

<template>
  <section class="space-y-4" aria-label="Bảng tin lớp" :aria-busy="loading">
    <div v-if="meta?.can_post || meta?.can_manage_posting" class="rounded-2xl border border-slate-200 bg-white p-4 shadow-sm sm:p-5">
      <div class="mb-3 flex flex-wrap items-center justify-between gap-x-4">
        <h2 class="font-bold text-slate-900">Đăng bài lên bảng tin</h2>
        <button
          v-if="meta.can_manage_posting"
          type="button"
          class="min-h-[44px] text-sm font-semibold text-blue-700 disabled:opacity-60"
          :disabled="saving || loading"
          :aria-pressed="meta.allow_student_posts"
          @click="save(`${endpoint}/settings`, 'PATCH', { allow_student_posts: !meta.allow_student_posts }, 'Đã cập nhật quyền đăng bài.')"
        >
          {{ meta.allow_student_posts ? 'Học sinh được đăng bài' : 'Học sinh không được đăng bài' }}
        </button>
      </div>
      <form v-if="meta.can_post" @submit.prevent="validContent(draft) && save(endpoint, 'POST', { content: draft }, 'Đã đăng bài.', () => { draft = '' })">
        <textarea v-model="draft" rows="3" maxlength="3000" aria-label="Nội dung bảng tin" placeholder="Đăng thông báo hoặc trao đổi với lớp..." class="w-full rounded-xl border border-slate-300 p-3 text-sm" />
        <div class="mt-2 flex justify-end">
          <button type="submit" :disabled="saving || loading || !validContent(draft)" class="min-h-[44px] rounded-xl bg-blue-700 px-5 text-sm font-semibold text-white hover:bg-blue-800 disabled:opacity-60">
            Đăng bài
          </button>
        </div>
      </form>
    </div>
    <p v-if="notice" role="status" class="text-sm text-emerald-800">{{ notice }}</p>
    <p v-if="writeError" role="alert" class="text-sm text-red-700">{{ writeError }}</p>
    <div class="flex flex-wrap items-center justify-between gap-2">
      <h2 class="font-bold text-slate-900">Bài viết trên bảng tin</h2>
      <span v-if="meta" class="text-sm text-slate-600">{{ meta.total }} bài đăng</span>
    </div>
    <p v-if="loading" role="status" class="text-sm text-slate-600">Đang tải bảng tin…</p>
    <div v-else-if="readError" role="alert" class="text-sm text-red-700">
      {{ readError }}
      <button type="button" class="ml-2 min-h-[44px] font-semibold underline" @click="load()">Thử lại</button>
    </div>
    <p v-else-if="!posts.length" class="text-sm text-slate-600">Chưa có bài viết.</p>
    <article v-for="post in posts" :key="post.public_id" class="rounded-2xl border border-slate-200 bg-white p-4 shadow-sm sm:p-5">
      <div class="flex flex-wrap items-start justify-between gap-x-4 text-sm">
        <div class="min-w-0">
          <strong class="break-words text-slate-900">{{ post.author_name }}</strong>
          <p class="text-xs text-slate-600">
            {{ post.author_type === 'TEACHER' ? 'Giáo viên' : 'Học sinh' }}
            <time v-if="post.created_at" :datetime="post.created_at"> · {{ dateFormat.format(new Date(post.created_at)) }}</time>
          </p>
        </div>
        <div class="flex flex-wrap items-center gap-2">
          <span v-if="post.is_pinned" class="rounded bg-amber-100 px-2 py-0.5 text-xs text-amber-800">Đã ghim</span>
          <span v-if="post.is_hidden" class="rounded bg-slate-100 px-2 py-0.5 text-xs text-slate-700">Đã ẩn</span>
          <button v-if="post.can_edit || post.can_pin || post.can_hide || post.can_delete" type="button"
            class="min-h-[44px] min-w-[44px] rounded-lg hover:bg-slate-100"
            aria-label="Tùy chọn bài viết" :aria-expanded="menuPost === post.public_id"
            :aria-controls="`feed-actions-${post.public_id}`"
            @click="menuPost = menuPost === post.public_id ? '' : post.public_id">•••</button>
        </div>
      </div>
      <div v-if="menuPost === post.public_id" :id="`feed-actions-${post.public_id}`" class="flex flex-wrap gap-x-4 border-y border-slate-100 text-sm">
        <button v-if="post.can_pin" :disabled="saving || loading" type="button" class="min-h-[44px] text-blue-700" @click="save(postUrl(post), 'PATCH', { is_pinned: !post.is_pinned }, post.is_pinned ? 'Đã bỏ ghim bài viết.' : 'Đã ghim bài viết.')">
          {{ post.is_pinned ? 'Bỏ ghim' : 'Ghim lên đầu' }}
        </button>
        <button v-if="post.can_hide && (post.author_type === 'STUDENT' || post.is_hidden)" :disabled="saving || loading" type="button" class="min-h-[44px] text-blue-700" @click="save(postUrl(post), 'PATCH', { is_hidden: !post.is_hidden }, post.is_hidden ? 'Đã hiện bài viết.' : 'Đã ẩn bài viết.')">
          {{ post.is_hidden ? 'Hiện bài viết' : 'Ẩn bài viết' }}
        </button>
        <button v-if="post.can_edit" type="button" class="min-h-[44px] text-blue-700" @click="editingPost = post.public_id; editedText = post.content; menuPost = ''">Sửa bài viết</button>
        <button v-if="post.can_delete" type="button" class="min-h-[44px] text-red-700" @click="pendingDelete = post; confirmDelete?.showModal()">Xóa bài viết</button>
      </div>
      <form v-if="editingPost === post.public_id" class="mt-2" @submit.prevent="validContent(editedText) && save(postUrl(post), 'PATCH', { content: editedText }, 'Đã sửa bài viết.', () => { editingPost = '' })">
        <textarea v-model="editedText" rows="3" maxlength="3000" aria-label="Sửa nội dung bài viết" class="w-full rounded-xl border border-slate-300 p-3 text-sm" />
        <div class="flex flex-wrap justify-end gap-2">
          <button type="button" class="min-h-[44px] px-4 text-sm" @click="editingPost = ''">Hủy</button>
          <button type="submit" :disabled="saving || loading || !validContent(editedText)" class="min-h-[44px] rounded-xl bg-blue-700 px-4 text-sm font-semibold text-white disabled:opacity-60">Lưu thay đổi</button>
        </div>
      </form>
      <details v-else-if="post.content.length > 240" class="mt-2 text-sm text-slate-700">
        <summary class="min-h-[44px] cursor-pointer break-words">{{ post.content.slice(0, 240) }}… <span class="font-semibold text-blue-700">Xem đầy đủ</span></summary>
        <p class="whitespace-pre-wrap break-words">{{ post.content }}</p>
      </details>
      <p v-else class="mt-2 whitespace-pre-wrap break-words text-sm text-slate-700">{{ post.content }}</p>
    </article>
    <nav v-if="meta && meta.last_page > 1" class="flex flex-wrap items-center justify-center gap-3 text-sm" aria-label="Trang bảng tin">
      <button type="button" class="min-h-[44px] px-3 text-blue-700 disabled:text-slate-500" :disabled="loading || saving || meta.current_page <= 1" @click="load(meta.current_page - 1)">Trang trước</button>
      <span>{{ meta.current_page }} / {{ meta.last_page }}</span>
      <button type="button" class="min-h-[44px] px-3 text-blue-700 disabled:text-slate-500" :disabled="loading || saving || meta.current_page >= meta.last_page" @click="load(meta.current_page + 1)">Trang sau</button>
    </nav>
    <dialog ref="confirmDelete" aria-labelledby="feed-delete-title" class="m-auto w-[calc(100%-2rem)] max-w-sm rounded-2xl bg-white p-5 shadow-xl backdrop:bg-slate-900/50">
      <h2 id="feed-delete-title" class="font-bold">Xóa bài viết khỏi bảng tin?</h2>
      <div class="mt-4 flex justify-end gap-2">
        <button type="button" autofocus class="min-h-[44px] px-4" @click="confirmDelete?.close()">Hủy</button>
        <button type="button" class="min-h-[44px] rounded-xl bg-red-700 px-4 text-white" :disabled="saving || loading" @click="pendingDelete && save(postUrl(pendingDelete), 'DELETE', undefined, 'Đã xóa bài viết.', () => confirmDelete?.close())">Xác nhận xóa</button>
      </div>
      <p v-if="writeError" role="alert" class="mt-2 text-sm text-red-700">{{ writeError }}</p>
    </dialog>
  </section>
</template>

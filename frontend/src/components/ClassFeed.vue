<script setup lang="ts">
import { onMounted, ref } from 'vue'
import { apiRequest, apiResponse, apiUpload } from '../services/api'

interface FeedAttachment {
  public_id: string
  name: string
  mime: string
  size: number
}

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
  attachments: FeedAttachment[]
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
const files = ref<File[]>([])
const fileInput = ref<HTMLInputElement>()
const menuPost = ref('')
const editingPost = ref('')
const editedText = ref('')
const pendingDelete = ref<FeedPost>()
const confirmDelete = ref<HTMLDialogElement>()
const fullPost = ref<FeedPost>()
const fullPostDialog = ref<HTMLDialogElement>()
const previewUrls = ref<Map<File, string>>(new Map())
const dateFormat = new Intl.DateTimeFormat('vi-VN', { dateStyle: 'short', timeStyle: 'short' })
const audioExtRe = /\.(mp3|wav|ogg|m4a|aac|caf|aif|aiff)$/i

function isAudio(file: FeedAttachment) {
  return file.mime.startsWith('audio/') || audioExtRe.test(file.name)
}

function formatSize(bytes: number) {
  if (bytes >= 1048576) return `${(bytes / 1048576).toFixed(1)} MiB`
  if (bytes >= 1024) return `${(bytes / 1024).toFixed(1)} KiB`
  return `${bytes} B`
}

function openFullPost(post: FeedPost) {
  fullPost.value = post
  fullPostDialog.value?.showModal()
}

function filePreview(file: File) {
  if (!file.type.startsWith('image/')) return ''
  let url = previewUrls.value.get(file)
  if (!url) {
    url = URL.createObjectURL(file)
    previewUrls.value.set(file, url)
  }
  return url
}

function removeSelectedFile(index: number) {
  const [removed] = files.value.splice(index, 1)
  if (removed) {
    const url = previewUrls.value.get(removed)
    if (url) {
      URL.revokeObjectURL(url)
      previewUrls.value.delete(removed)
    }
  }
}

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
    if (payload instanceof FormData) await apiUpload(url, payload)
    else await apiRequest(url, { method, body: JSON.stringify(payload) })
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

function selectFiles(event: Event) {
  const selected = Array.from((event.target as HTMLInputElement).files ?? [])
  if (selected.length + files.value.length > 5 || selected.some(file => file.size > 50 * 1024 * 1024)) {
    writeError.value = 'Mỗi bài có tối đa 5 tệp, 50 MiB mỗi tệp.'
  } else {
    files.value.push(...selected)
    writeError.value = ''
  }
  if (fileInput.value) fileInput.value.value = ''
}

function publish() {
  if (!validContent(draft.value)) return
  let payload: object = { content: draft.value }
  if (files.value.length) {
    const body = new FormData()
    body.append('content', draft.value)
    for (const file of files.value) body.append('attachments[]', file)
    payload = body
  }
  return save(props.endpoint, 'POST', payload, 'Đã đăng bài.', () => {
    draft.value = ''
    files.value = []
  })
}

const rasterTypes = new Set(['image/jpeg', 'image/png', 'image/webp', 'image/gif'])

function attachmentUrl(post: FeedPost, file: FeedAttachment, action: 'view' | 'download') {
  const classroom = props.endpoint.slice(0, -'/feed'.length)
  return `${classroom}/posts/${encodeURIComponent(post.public_id)}/attachments/${encodeURIComponent(file.public_id)}/${action}`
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
      <form v-if="meta.can_post" @submit.prevent="publish">
        <textarea v-model="draft" rows="3" maxlength="3000" aria-label="Nội dung bảng tin" placeholder="Đăng thông báo hoặc trao đổi với lớp..." class="w-full rounded-xl border border-slate-300 p-3 text-sm" />
        <label class="mt-2 block rounded-xl border border-dashed border-slate-300 p-3 text-sm font-semibold">
          Đính kèm tệp, ảnh, video hoặc âm thanh
          <input ref="fileInput" type="file" multiple class="mt-1 block w-full text-sm" :disabled="saving || files.length >= 5"
            accept=".pdf,.doc,.docx,.xls,.xlsx,.ppt,.pptx,.txt,.csv,.jpg,.jpeg,.png,.webp,.gif,.mp3,.wav,.ogg,.m4a,.aac,.caf,.aif,.aiff,.mp4,.webm,.mov,.m4v,.zip,.rar,.7z"
            @change="selectFiles">
          <span class="mt-1 block text-xs font-normal text-slate-600">Tối đa 5 tệp · 50 MiB/tệp</span>
        </label>
        <ul v-if="files.length" class="mt-2 space-y-1">
          <li v-for="(file, index) in files" :key="`${file.name}-${index}`" class="flex items-center justify-between gap-2 rounded-lg bg-slate-50 px-3 py-1.5 text-sm">
            <div class="flex min-w-0 items-center gap-2">
              <img v-if="filePreview(file)" :src="filePreview(file)" :alt="file.name" class="h-10 w-10 shrink-0 rounded object-cover" />
              <div class="min-w-0">
                <span class="block break-words font-medium">{{ file.name }}</span>
                <span class="text-xs text-slate-500">{{ formatSize(file.size) }}</span>
              </div>
            </div>
            <button type="button" class="min-h-[44px] shrink-0 px-2 font-semibold text-red-700" :aria-label="`Bỏ ${file.name}`"
              :disabled="saving" @click="removeSelectedFile(index)">Bỏ</button>
          </li>
        </ul>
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
    <article v-for="post in posts" :key="post.public_id"
      class="rounded-2xl border p-4 shadow-sm sm:p-5"
      :class="[
        post.is_pinned ? 'border-amber-300 bg-amber-50/40' : 'border-slate-200 bg-white',
        post.is_hidden ? 'opacity-70' : '',
      ]">
      <div class="flex flex-wrap items-start justify-between gap-x-4 text-sm">
        <div class="flex min-w-0 items-center gap-3">
          <span class="inline-flex h-9 w-9 shrink-0 items-center justify-center rounded-full text-xs font-bold"
            :class="post.author_type === 'TEACHER' ? 'bg-blue-100 text-blue-700' : 'bg-emerald-100 text-emerald-700'">
            {{ post.author_name.slice(0, 1).toUpperCase() }}
          </span>
          <div class="min-w-0">
            <div class="flex flex-wrap items-center gap-2">
              <strong class="break-words text-slate-900">{{ post.author_name }}</strong>
              <span class="rounded-full px-2 py-0.5 text-[11px] font-semibold"
                :class="post.author_type === 'TEACHER' ? 'bg-blue-50 text-blue-700' : 'bg-emerald-50 text-emerald-700'">
                {{ post.author_type === 'TEACHER' ? 'Giáo viên' : 'Học sinh' }}
              </span>
            </div>
            <p v-if="post.created_at" class="text-xs text-slate-500">
              <time :datetime="post.created_at">{{ dateFormat.format(new Date(post.created_at)) }}</time>
            </p>
          </div>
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
      <div v-else-if="post.content.length > 240" class="mt-2 text-sm text-slate-700">
        <p class="whitespace-pre-wrap break-words">{{ post.content.slice(0, 240) }}…</p>
        <button type="button" class="mt-1 min-h-[44px] text-sm font-semibold text-blue-700 hover:underline" @click="openFullPost(post)">Xem đầy đủ</button>
      </div>
      <p v-else class="mt-2 whitespace-pre-wrap break-words text-sm text-slate-700">{{ post.content }}</p>
      <ul v-if="post.attachments?.length" class="mt-3 grid gap-3 sm:grid-cols-2" aria-label="Tệp đính kèm">
        <li v-for="file in post.attachments" :key="file.public_id" class="min-w-0 space-y-1 rounded-xl border border-slate-200 bg-white p-2.5">
          <img v-if="rasterTypes.has(file.mime)" :src="attachmentUrl(post, file, 'view')" :alt="file.name" loading="lazy" class="max-h-64 w-full rounded-lg object-contain">
          <audio v-else-if="isAudio(file)" :src="attachmentUrl(post, file, 'view')" :aria-label="file.name" controls preload="none" class="w-full max-w-full"></audio>
          <video v-else-if="file.mime.startsWith('video/')" :src="attachmentUrl(post, file, 'view')" :aria-label="file.name" controls preload="none" class="w-full rounded-lg"></video>
          <p class="break-words text-sm font-semibold">{{ file.name }}</p>
          <p class="text-xs text-slate-600">{{ formatSize(file.size) }}</p>
          <div class="flex flex-wrap gap-3">
            <a v-if="rasterTypes.has(file.mime) || file.mime === 'application/pdf'" :href="attachmentUrl(post, file, 'view')" target="_blank" rel="noopener" class="inline-flex min-h-[44px] items-center text-sm font-semibold text-blue-700">Xem đầy đủ</a>
            <a :href="attachmentUrl(post, file, 'download')" class="inline-flex min-h-[44px] items-center text-sm font-semibold text-blue-700">Tải xuống</a>
          </div>
        </li>
      </ul>
    </article>
    <dialog ref="fullPostDialog" aria-labelledby="feed-full-post-title" class="m-auto max-h-[85vh] w-[calc(100%-2rem)] max-w-2xl overflow-y-auto rounded-2xl bg-white p-5 shadow-xl backdrop:bg-slate-900/50">
      <div v-if="fullPost" class="space-y-3">
        <div class="flex items-start justify-between gap-3">
          <div>
            <h2 id="feed-full-post-title" class="font-bold text-slate-900">{{ fullPost.author_name }}</h2>
            <p class="text-xs text-slate-500">
              {{ fullPost.author_type === 'TEACHER' ? 'Giáo viên' : 'Học sinh' }}
              <span v-if="fullPost.created_at"> · {{ dateFormat.format(new Date(fullPost.created_at)) }}</span>
            </p>
          </div>
          <button type="button" class="min-h-[44px] rounded-lg border px-3 text-sm font-semibold" @click="fullPostDialog?.close()">Đóng</button>
        </div>
        <p class="whitespace-pre-wrap break-words text-sm leading-relaxed text-slate-800">{{ fullPost.content }}</p>
      </div>
    </dialog>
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

<script setup lang="ts">
import { computed, onMounted, ref } from 'vue'
import { apiRequest, type AuthUser } from '../services/api'
import { useAuthStore } from '../stores/auth'

interface PackageItem {
  code: string
  name: string
  description: string | null
  price_year: string
  max_active_classes: number | null
  duration_days: number | null
  badge: string | null
}

const auth = useAuthStore()
const visitor = ref<AuthUser | null>(auth.user)
const packages = ref<PackageItem[]>([])
const loading = ref(true)
const error = ref(false)
const amount = new Intl.NumberFormat('vi-VN', { maximumFractionDigits: 0 })
const packageFeatures = [
  'Không giới hạn học sinh',
  'Không giới hạn bài tập và đề thi',
  'Truy cập các tính năng dành cho giáo viên',
  'Lớp lưu trữ giải phóng quota'
]
const questions = [
  { title: 'Quota lớp học được tính như thế nào?', answer: 'Hệ thống tính các lớp đang hoạt động. Khi kết thúc năm học hoặc học kỳ, thầy cô có thể lưu trữ lớp. Học liệu, điểm số và bài làm được giữ lại.' },
  { title: 'Khi hết hạn gói, dữ liệu của tôi có bị xóa không?', answer: 'Dữ liệu lớp học, học sinh, bài tập và đề thi được giữ lại. Kiểm tra hạn mức trong tài khoản trước khi tạo lớp mới.' },
  { title: 'Nâng cấp gói giữa kỳ có bị mất ngày sử dụng không?', answer: 'Kiểm tra thời hạn và số tiền hiển thị trong trang Gói dịch vụ trước khi chọn nâng cấp.' },
  { title: 'Gia hạn sớm có bị thiệt ngày không?', answer: 'Kiểm tra thời hạn hiện tại và thời hạn áp dụng cho gói gia hạn trong tài khoản.' }
]

const teacher = computed(() => visitor.value?.active_workspace_role === 'teacher')
const action = computed(() => {
  if (teacher.value) return '/teacher/subscription'
  return visitor.value ? '/app' : '/register'
})

function isFree(pkg: PackageItem) {
  return pkg.code === 'FREE' || Number(pkg.price_year) <= 0
}

async function loadPackages() {
  loading.value = true
  error.value = false
  try {
    packages.value = await apiRequest<PackageItem[]>('/api/v1/packages')
  } catch {
    error.value = true
  } finally {
    loading.value = false
  }
}

onMounted(() => {
  void loadPackages()
  if (!auth.loaded) {
    void apiRequest<AuthUser>('/api/v1/auth/session')
      .then(user => { visitor.value = user })
      .catch(() => { visitor.value = null })
  }
})
</script>

<template>
  <div class="ec-public-copy text-slate-700">
    <div class="border-b border-slate-200/80 bg-white py-2.5">
      <div class="mx-auto flex max-w-7xl items-center justify-between px-4 text-xs text-slate-500 sm:px-6 lg:px-8">
        <nav aria-label="Đường dẫn" class="flex items-center gap-2">
          <RouterLink to="/" class="hover:text-blue-600">Trang chủ</RouterLink>
          <span aria-hidden="true">›</span>
          <span aria-current="page" class="font-semibold text-slate-800">Bảng giá</span>
        </nav>
        <RouterLink to="/" class="font-bold text-blue-600 hover:underline">← Về trang chủ</RouterLink>
      </div>
    </div>
    <main class="min-h-screen bg-slate-50 py-12 sm:py-16">
      <div class="mx-auto max-w-7xl space-y-12 px-4 sm:px-6 lg:px-8">
        <header class="mx-auto max-w-3xl space-y-4 text-center">
          <p class="inline-flex rounded-full bg-blue-100 px-3.5 py-1.5 text-xs font-bold uppercase tracking-wider text-blue-800">Mô hình định giá minh bạch</p>
          <h1 class="text-3xl font-black leading-tight tracking-tight text-slate-900 sm:text-5xl">Bảng giá gói dịch vụ EasyConnect</h1>
          <p class="text-lg font-bold text-blue-600 sm:text-xl">Không giới hạn học sinh. Chỉ trả phí theo số lớp bạn quản lý.</p>
          <p class="mx-auto max-w-2xl text-sm leading-relaxed text-slate-600">Bạn không bị giới hạn số học sinh trong một lớp, số bài tập hay đề kiểm tra. Lớp học lưu trữ không chiếm quota.</p>
        </header>
        <p v-if="loading" role="status" class="text-center text-sm text-slate-600">Đang tải các gói dịch vụ…</p>
        <div v-else-if="error" class="space-y-3 text-center">
          <p role="alert" class="text-sm text-red-700">Không thể tải bảng giá.</p>
          <button type="button" class="min-h-[44px] rounded-xl bg-blue-600 px-4 font-semibold text-white" @click="loadPackages">Thử lại</button>
        </div>
        <p v-else-if="!packages.length" role="status" class="text-center text-sm text-slate-600">Hiện chưa có gói dịch vụ đang mở.</p>
        <div v-else class="grid grid-cols-1 gap-6 pt-4 md:grid-cols-2 lg:grid-cols-4">
          <article
            v-for="pkg in packages"
            :key="pkg.code"
            class="relative flex flex-col justify-between overflow-hidden rounded-3xl border-2 bg-white p-6 transition-all hover:-translate-y-1 hover:shadow-xl sm:p-7"
            :class="pkg.badge ? 'border-blue-600 shadow-2xl ring-4 ring-blue-500/10' : 'border-slate-200 shadow-sm'"
          >
            <div v-if="pkg.badge" class="absolute right-0 top-0 rounded-bl-2xl bg-gradient-to-l from-blue-600 to-indigo-600 px-4 py-1.5 text-[11px] font-black uppercase tracking-wider text-white">{{ pkg.badge }}</div>
            <div>
              <p class="text-xs font-extrabold uppercase tracking-wider text-slate-500">{{ pkg.code }}</p>
              <h2 class="mt-1 text-2xl font-black text-slate-900">{{ pkg.name }}</h2>
              <p class="mt-2 min-h-[36px] text-xs leading-relaxed text-slate-500">{{ pkg.description }}</p>
              <div class="mt-6 border-b border-slate-100 pb-6">
                <div class="flex flex-wrap items-baseline gap-1.5">
                  <strong class="text-3xl font-black text-slate-900 sm:text-4xl">{{ amount.format(isFree(pkg) ? 0 : Number(pkg.price_year)) }}đ</strong>
                  <span v-if="!isFree(pkg)" class="text-xs font-semibold text-slate-500">/ năm</span>
                </div>
                <p class="mt-1 text-[11px] text-slate-500">{{ pkg.duration_days == null ? 'Sử dụng không giới hạn thời gian' : `${pkg.duration_days} ngày sử dụng` }}</p>
              </div>
              <ul class="mt-6 space-y-3.5 text-xs">
                <li class="flex items-start gap-3">
                  <span aria-hidden="true" class="grid h-5 w-5 shrink-0 place-items-center rounded-full bg-blue-100 font-bold text-blue-700">✓</span>
                  <div>
                    <strong class="text-sm text-slate-900">{{ pkg.max_active_classes == null ? 'Không giới hạn' : `${pkg.max_active_classes} lớp` }}</strong>
                    <p class="text-[11px] text-slate-500">đang hoạt động</p>
                  </div>
                </li>
                <li v-for="feature in packageFeatures" :key="feature" class="flex items-center gap-3">
                  <span aria-hidden="true" class="grid h-5 w-5 shrink-0 place-items-center rounded-full bg-emerald-100 font-bold text-emerald-700">✓</span>
                  {{ feature }}
                </li>
              </ul>
            </div>
            <div class="mt-8 border-t border-slate-100 pt-6">
              <a v-if="action === '/app'" href="/app" class="block rounded-xl bg-slate-100 px-4 py-3 text-center text-xs font-bold text-slate-700 hover:bg-slate-200">Về không gian làm việc</a>
              <RouterLink v-else :to="action" class="block rounded-xl px-4 py-3 text-center text-xs font-bold uppercase tracking-wider text-white shadow-sm" :class="pkg.badge ? 'bg-blue-600 hover:bg-blue-700' : 'bg-slate-900 hover:bg-slate-800'">
                {{ teacher ? 'Chọn gói trong tài khoản' : (isFree(pkg) ? 'Bắt đầu miễn phí' : 'Đăng ký sử dụng') }} →
              </RouterLink>
            </div>
          </article>
        </div>
        <section class="space-y-8 rounded-3xl border border-slate-200 bg-white p-8 shadow-sm sm:p-12">
          <div class="border-b border-slate-100 pb-4">
            <h2 class="text-2xl font-black tracking-tight text-slate-900">Câu hỏi thường gặp về gói dịch vụ</h2>
            <p class="mt-1 text-xs text-slate-500">Thông tin về quota, nâng cấp và gia hạn tài khoản.</p>
          </div>
          <div class="grid grid-cols-1 gap-8 text-xs text-slate-600 sm:text-sm md:grid-cols-2">
            <div v-for="question in questions" :key="question.title" class="space-y-2">
              <h3 class="text-base font-bold text-slate-900">{{ question.title }}</h3>
              <p class="leading-relaxed">{{ question.answer }}</p>
            </div>
          </div>
        </section>
        <p class="pt-6 text-center">
          <RouterLink to="/" class="text-xs font-semibold text-slate-500 hover:text-slate-800">← Quay lại trang chủ EasyConnect</RouterLink>
        </p>
      </div>
    </main>
  </div>
</template>

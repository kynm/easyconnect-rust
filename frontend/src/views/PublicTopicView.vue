<script setup lang="ts">
import { computed } from 'vue'
import { useRoute } from 'vue-router'
import PublicShell from '../components/PublicShell.vue'
import { CORE_FEATURES } from '../data/publicContent'

const route = useRoute()

interface TopicContent {
  badge: string
  title: string
  subtitle: string
  highlights: Array<{ title: string; body: string }>
  showAllFeatures?: boolean
  showInstallGuide?: boolean
  image?: string
}

const TOPICS: Record<string, TopicContent> = {
  '/gioi-thieu': {
    badge: 'Về EasyConnect',
    title: 'Nền tảng giáo dục độc lập cho Giáo viên & Học sinh',
    subtitle:
      'EasyConnect được kiến trúc để giáo viên và trung tâm đào tạo tự chủ toàn bộ lớp học, học liệu trên Google Drive cá nhân, bài tập và khảo thí trực tuyến.',
    highlights: [
      {
        title: 'Độc lập hoàn toàn',
        body: 'Hoạt động độc lập 100% với tài khoản, lớp học, ngân hàng đề, bảng điểm và Google Drive của chính giáo viên.'
      },
      {
        title: 'An toàn dữ liệu & Multi-Tenant',
        body: 'Cô lập dữ liệu tuyệt đối theo từng không gian làm việc, hỗ trợ tên miền riêng của trung tâm/giáo viên.'
      }
    ]
  },
  '/tinh-nang': {
    badge: 'Tính năng nền tảng',
    title: '8 nhóm tính năng phục vụ giảng dạy & kiểm tra thực tế',
    subtitle: 'Tất cả tính năng đều vận hành trên dữ liệu thực tế với phân quyền chặt chẽ phía máy chủ.',
    highlights: [],
    showAllFeatures: true,
    image: '/images/drive-teacher-workspace.webp'
  },
  '/hoc-sinh': {
    badge: 'Dành cho Học sinh',
    title: 'Góc học tập tập trung, làm bài & thi trực tuyến mượt mà',
    subtitle:
      'Tham gia lớp chỉ bằng mã 6 ký tự hoặc link mời /j/{token}, xem lịch học tuần, nộp bài tập và làm bài thi có tự động lưu đáp án.',
    highlights: [
      {
        title: 'Tham gia lớp nhanh chóng',
        body: 'Hỗ trợ tham gia lớp tự động hoặc chờ giáo viên phê duyệt theo cấu hình từng lớp.'
      },
      {
        title: 'Thi trực tuyến tin cậy',
        body: 'Hiển thị đồng hồ máy chủ rõ ràng, tự động lưu đáp án theo thời gian thực và khôi phục an toàn khi tải lại trang.'
      }
    ],
    image: '/images/student-study-hero.webp'
  },
  '/trung-tam-giao-duc': {
    badge: 'Trung tâm & Trường học',
    title: 'Kiến trúc Multi-Tenant & Tên miền riêng chuyên nghiệp',
    subtitle:
      'Mỗi trung tâm giáo dục có thể sử dụng tên miền riêng kèm SSL tự động, logo và màu sắc thương hiệu riêng trên nền tảng EasyConnect.',
    highlights: [
      {
        title: 'Tên miền riêng & PWA thương hiệu riêng',
        body: 'Học sinh truy cập trực tiếp tên miền của trung tâm và cài đặt ứng dụng PWA mang nhận diện riêng.'
      },
      {
        title: 'Phân quyền đội ngũ giảng dạy',
        body: 'Hỗ trợ Chủ lớp (OWNER), Giáo viên cộng tác (TEACHER) và Trợ giảng (ASSISTANT) với phân quyền minh bạch.'
      }
    ]
  },
  '/ket-qua-hoc-tap': {
    badge: 'Kết quả & Đánh giá',
    title: 'Bảng điểm tổng hợp, nhận xét & lộ trình học tập',
    subtitle:
      'Theo dõi điểm kiểm tra trắc nghiệm, điểm bài tập tự luận nộp file, nhận xét định kỳ và tiến độ từng chặng lộ trình.',
    highlights: [
      {
        title: 'Chấm điểm & Nhật ký minh bạch',
        body: 'Mọi điều chỉnh điểm bài thi đều lưu lý do và lịch sử kiểm toán; bài tự luận hỗ trợ lưu nháp trước khi công bố.'
      },
      {
        title: 'Lộ trình cá nhân hóa',
        body: 'Học sinh chỉ xem được tiến độ và đánh giá của riêng mình, tuyệt đối không rò rỉ điểm của bạn cùng lớp.'
      }
    ]
  },
  '/bao-mat': {
    badge: 'Kiến trúc Bảo mật',
    title: 'Bảo mật đa tầng, che giấu ID nội bộ & chống gian lận thi cử',
    subtitle:
      'EasyConnect tuân thủ nguyên tắc phòng vệ chiều sâu từ phiên đăng nhập, phân quyền đối tượng đến kiểm định tệp tải lên.',
    highlights: [
      {
        title: 'Định danh ULID & Session HttpOnly',
        body: 'Không lộ khóa số tự tăng nội bộ; cookie phiên HttpOnly gắn chặt theo tên miền hiện tại và mật khẩu băm Argon2id.'
      },
      {
        title: 'Snapshot bất biến & Chống rò rỉ đáp án',
        body: 'Đề thi được đóng băng thành snapshot khi bắt đầu; đáp án đúng không bao giờ gửi xuống trình duyệt khi bài thi đang diễn ra.'
      }
    ]
  },
  '/support': {
    badge: 'Hỗ trợ kỹ thuật',
    title: 'Kênh hỗ trợ người dùng EasyConnect',
    subtitle: 'Liên hệ đội ngũ kỹ thuật khi gặp sự cố đăng nhập, kết nối Google Drive hoặc cấu hình tên miền riêng.',
    highlights: [
      {
        title: 'Hỗ trợ qua Email & Tài liệu trực tuyến',
        body: 'Xem trước Trung tâm Hướng dẫn và trang FAQ để xử lý nhanh các tình huống thường gặp.'
      },
      {
        title: 'Khôi phục tài khoản an toàn',
        body: 'Sử dụng liên kết khôi phục qua email đã xác minh hoặc mã khôi phục ngoại tuyến 192-bit được cấp khi đăng ký.'
      }
    ]
  },
  '/huong-dan-cai-dat': {
    badge: 'Ứng dụng PWA',
    title: 'Cài đặt EasyConnect lên Điện thoại & Máy tính',
    subtitle: 'Cài đặt trực tiếp từ trình duyệt Chrome, Edge hoặc Safari để mở nhanh như ứng dụng gốc.',
    highlights: [],
    showInstallGuide: true
  }
}

const current = computed<TopicContent>(() => TOPICS[route.path] ?? TOPICS['/gioi-thieu'])
</script>

<template>
  <PublicShell>
    <div class="mx-auto max-w-6xl space-y-8 px-4 py-10">
      <section class="ec-banner-gradient rounded-2xl p-6 sm:p-10">
        <span class="inline-flex rounded-full bg-blue-100 px-3 py-1 text-xs font-bold text-blue-700">
          {{ current.badge }}
        </span>
        <h1 class="mt-3 text-2xl font-extrabold text-slate-900 sm:text-4xl">{{ current.title }}</h1>
        <p class="mt-3 max-w-3xl text-base text-slate-600">{{ current.subtitle }}</p>
      </section>

      <div v-if="current.image" class="overflow-hidden rounded-2xl border border-slate-200 bg-white p-4 shadow-sm">
        <img :src="current.image" :alt="current.title" class="mx-auto max-h-96 w-auto rounded-xl object-contain" />
      </div>

      <section v-if="current.highlights.length" class="grid grid-cols-1 gap-5 sm:grid-cols-2">
        <article
          v-for="item in current.highlights"
          :key="item.title"
          class="rounded-2xl border border-slate-200 bg-white p-6 shadow-sm"
        >
          <h2 class="text-lg font-bold text-slate-900">{{ item.title }}</h2>
          <p class="mt-2 text-sm leading-relaxed text-slate-600">{{ item.body }}</p>
        </article>
      </section>

      <section v-if="current.showAllFeatures" class="grid grid-cols-1 gap-4 sm:grid-cols-2 lg:grid-cols-4">
        <article
          v-for="f in CORE_FEATURES"
          :key="f.id"
          class="rounded-2xl border border-slate-200 bg-white p-5 shadow-sm"
        >
          <span class="text-xs font-bold text-blue-600">0{{ f.id }}</span>
          <h2 class="mt-1 font-bold text-slate-900">{{ f.title }}</h2>
          <p class="mt-2 text-sm text-slate-600">{{ f.description }}</p>
        </article>
      </section>

      <section v-if="current.showInstallGuide" class="grid grid-cols-1 gap-5 sm:grid-cols-2">
        <article class="rounded-2xl border border-slate-200 bg-white p-6 shadow-sm">
          <h2 class="text-lg font-bold text-slate-900">Trên Android (Chrome / Edge)</h2>
          <ol class="mt-3 list-decimal space-y-2 pl-5 text-sm text-slate-600">
            <li>Mở <strong>https://connect.easycheck.io.vn</strong> bằng Chrome.</li>
            <li>Nhấn biểu tượng menu <strong>⋮</strong> ở góc trên bên phải.</li>
            <li>Chọn <strong>Cài đặt ứng dụng (Install app)</strong> hoặc <strong>Thêm vào Màn hình chính</strong>.</li>
          </ol>
        </article>
        <article class="rounded-2xl border border-slate-200 bg-white p-6 shadow-sm">
          <h2 class="text-lg font-bold text-slate-900">Trên iPhone / iPad (Safari)</h2>
          <ol class="mt-3 list-decimal space-y-2 pl-5 text-sm text-slate-600">
            <li>Mở <strong>https://connect.easycheck.io.vn</strong> bằng trình duyệt Safari.</li>
            <li>Nhấn nút <strong>Chia sẻ (Share)</strong> ở thanh dưới.</li>
            <li>Cuộn xuống chọn <strong>Thêm vào Màn hình chính (Add to Home Screen)</strong>.</li>
          </ol>
        </article>
      </section>
    </div>
  </PublicShell>
</template>

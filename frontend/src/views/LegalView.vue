<script setup lang="ts">
import { computed } from 'vue'
import { useRoute } from 'vue-router'
import PublicShell from '../components/PublicShell.vue'

const route = useRoute()
const docType = computed(() => {
  if (route.path === '/terms-of-service') return 'terms'
  if (route.path === '/data-deletion') return 'deletion'
  return 'privacy'
})
</script>

<template>
  <PublicShell>
    <div class="mx-auto max-w-4xl px-4 py-10">
      <article class="rounded-2xl border border-slate-200 bg-white p-6 shadow-sm sm:p-10">
        <template v-if="docType === 'privacy'">
          <h1 class="text-2xl font-extrabold text-slate-900 sm:text-3xl">Chính sách bảo mật (Privacy Policy)</h1>
          <p class="mt-2 text-xs text-slate-500">Áp dụng cho https://connect.easycheck.io.vn</p>
          <div class="mt-6 space-y-5 text-sm leading-relaxed text-slate-700">
            <p>
              EasyConnect chỉ thu thập dữ liệu tối thiểu để phục vụ quản lý lớp học, học liệu, bài tập và kiểm tra trực tuyến độc lập.
            </p>
            <section class="rounded-xl border border-blue-200 bg-blue-50/70 p-4">
              <h2 class="font-bold text-blue-900">Tuân thủ Google API Services User Data Policy (Limited Use)</h2>
              <ul class="mt-2 list-disc space-y-1.5 pl-5 text-blue-900">
                <li>Đăng nhập Google chỉ yêu cầu các phạm vi tối thiểu: <code>openid</code>, <code>email</code>, <code>profile</code>.</li>
                <li>Kết nối Google Drive cá nhân chỉ thực hiện khi giáo viên chủ động cấp quyền và chỉ thao tác trong phạm vi thư mục EasyConnect được ủy quyền.</li>
                <li>Không bán dữ liệu, không dùng cho quảng cáo và không dùng dữ liệu người dùng Google để huấn luyện AI.</li>
              </ul>
            </section>
            <p>
              Phiên đăng nhập sử dụng cookie <code>HttpOnly</code>, gắn chặt theo tên miền hiện tại và mật khẩu mới được băm bằng Argon2id.
            </p>
          </div>
        </template>

        <template v-else-if="docType === 'terms'">
          <h1 class="text-2xl font-extrabold text-slate-900 sm:text-3xl">Điều khoản dịch vụ (Terms of Service)</h1>
          <div class="mt-6 space-y-4 text-sm leading-relaxed text-slate-700">
            <p>Người dùng chịu trách nhiệm bảo mật thông tin tài khoản, mã khôi phục ngoại tuyến và nội dung học liệu tải lên hệ thống.</p>
            <p>Nghiêm cấm hành vi can thiệp vào kỳ thi trực tuyến, tải lên mã độc hoặc truy cập trái phép dữ liệu lớp học khác.</p>
            <p>Gói dịch vụ SaaS giáo viên áp dụng hạn mức lớp học đang hoạt động theo từng gói đã công bố tại trang Bảng giá.</p>
          </div>
        </template>

        <template v-else>
          <h1 class="text-2xl font-extrabold text-slate-900 sm:text-3xl">Hướng dẫn Yêu cầu Xóa Dữ liệu (Data Deletion)</h1>
          <div class="mt-6 space-y-4 text-sm leading-relaxed text-slate-700">
            <p>Người dùng có thể hủy liên kết Google Drive hoặc Google Sign-In bất kỳ lúc nào trong phần Cài đặt tài khoản mà không ảnh hưởng đến tệp trên Drive cá nhân của bạn.</p>
            <p>Để yêu cầu xóa hoàn toàn tài khoản và dữ liệu cá nhân khỏi máy chủ EasyConnect, vui lòng gửi yêu cầu từ email đã xác minh hoặc liên hệ qua trang Hỗ trợ.</p>
          </div>
        </template>
      </article>
    </div>
  </PublicShell>
</template>

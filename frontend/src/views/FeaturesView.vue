<script setup lang="ts">
import { ref } from 'vue'
import HomeFooter from '../components/HomeFooter.vue'
import '../assets/core-features.css'
import '../assets/student-feature-hero.css'

const mobileMenuOpen = ref(false)
</script>

<template>
  <div class="ec-public-copy text-slate-700">
    <!-- Main Navigation Bar -->
    <header class="bg-white/95 backdrop-blur-md border-b border-slate-200/80 sticky top-0 z-50 transition-all duration-200" @keydown.esc="mobileMenuOpen = false">
        <div class="max-w-7xl mx-auto px-4 sm:px-6 lg:px-8 min-h-16 sm:min-h-20 flex items-center justify-between gap-2 py-2">
            <!-- Brand Logo -->
            <RouterLink to="/" class="flex min-w-0 items-center gap-2 sm:gap-3 group focus:outline-none focus-visible:ring-2 focus-visible:ring-blue-600 rounded-xl" aria-label="EasyConnect - Trang chủ">
                <img src="/images/logo-ui.webp" alt="EasyConnect Logo" class="h-8 w-8 shrink-0 object-contain sm:h-9 sm:w-9 transition-transform group-hover:scale-105" width="36" height="36">
                <div class="flex flex-col">
                    <span class="text-xl sm:text-2xl font-black text-slate-900 tracking-tight leading-none">EasyConnect</span>
                    <span class="text-[9px] sm:text-[10px] font-bold text-blue-600 tracking-wider uppercase mt-1">
                                                    QUẢN LÝ LỚP HỌC VÀ KIỂM TRA TRỰC TUYẾN
                                            </span>
                </div>
            </RouterLink>

            <!-- Streamlined Desktop Navigation -->
            <nav class="hidden lg:flex items-center space-x-8 text-sm font-semibold text-slate-600" aria-label="Điều hướng chính">
                <RouterLink to="/" class="hover:text-blue-600 transition-colors">Trang chủ</RouterLink>
                <RouterLink to="/tinh-nang" class="text-blue-600 font-bold transition-colors relative py-1 after:absolute after:bottom-0 after:left-0 after:right-0 after:h-0.5 after:bg-blue-600 after:rounded-full">Tính năng</RouterLink>
                <RouterLink to="/hoc-sinh" class="hover:text-blue-600 transition-colors">Dành cho học sinh</RouterLink>
                <RouterLink to="/huong-dan" class="hover:text-blue-600 transition-colors">Hướng dẫn</RouterLink>
                <RouterLink to="/pricing" class="hover:text-blue-600 transition-colors">Bảng giá</RouterLink>
                <RouterLink to="/faq" class="hover:text-blue-600 transition-colors">Câu hỏi thường gặp</RouterLink>
            </nav>

            <!-- CTA Actions & Mobile Toggle -->
            <div class="flex items-center gap-3">
                                    <RouterLink to="/login" class="hidden items-center sm:inline-flex px-4 py-2 sm:px-5 sm:py-2.5 text-xs sm:text-sm font-bold rounded-xl text-white bg-blue-600 hover:bg-blue-700 transition-all shadow-md shadow-blue-500/20 hover:scale-[1.02]">
                        <span>Kết nối ngay</span>
                        <svg class="w-4 h-4 ml-1.5" fill="none" stroke="currentColor" viewBox="0 0 24 24"><path stroke-linecap="round" stroke-linejoin="round" stroke-width="2.5" d="M14 5l7 7m0 0l-7 7m7-7H3"/></svg>
                    </RouterLink>

                <!-- Mobile Menu Button -->
                <button type="button" aria-controls="features-menu" :aria-expanded="mobileMenuOpen" @click="mobileMenuOpen = !mobileMenuOpen" class="lg:hidden min-h-[44px] min-w-[44px] p-2 rounded-xl text-slate-600 hover:text-slate-900 hover:bg-slate-100 focus-visible:ring-2 focus-visible:ring-blue-600" aria-label="Mở menu">
                    <svg v-if="!mobileMenuOpen" class="w-6 h-6" fill="none" stroke="currentColor" viewBox="0 0 24 24"><path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M4 6h16M4 12h16M4 18h16"/></svg>
                    <svg v-else class="w-6 h-6" fill="none" stroke="currentColor" viewBox="0 0 24 24"><path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M6 18L18 6M6 6l12 12"/></svg>
                </button>
            </div>
        </div>

        <!-- Mobile Dropdown Menu -->
        <div v-show="mobileMenuOpen" id="features-menu" class="lg:hidden bg-white border-b border-slate-200 px-4 pt-3 pb-6 space-y-2">
            <RouterLink to="/" class="block px-3 py-2 rounded-xl text-base font-semibold text-slate-700 hover:bg-slate-50">Trang chủ</RouterLink>
            <RouterLink to="/tinh-nang" class="block px-3 py-2 rounded-xl text-base font-bold text-blue-600 bg-blue-50">Tính năng</RouterLink>
            <RouterLink to="/hoc-sinh" class="block px-3 py-2 rounded-xl text-base font-semibold text-slate-700 hover:bg-slate-50">Dành cho học sinh</RouterLink>
            <RouterLink to="/huong-dan" class="block px-3 py-2 rounded-xl text-base font-semibold text-slate-700 hover:bg-slate-50">Hướng dẫn sử dụng</RouterLink>
            <RouterLink to="/pricing" class="block px-3 py-2 rounded-xl text-base font-semibold text-slate-700 hover:bg-slate-50">Bảng giá dịch vụ</RouterLink>
            <RouterLink to="/faq" class="block px-3 py-2 rounded-xl text-base font-semibold text-slate-700 hover:bg-slate-50">Câu hỏi thường gặp</RouterLink>
            <div class="pt-2">
                <RouterLink to="/login" class="w-full inline-flex items-center justify-center px-4 py-2.5 rounded-xl text-sm font-bold text-white bg-blue-600 hover:bg-blue-700 shadow-sm">
                    Kết nối ngay &rarr;
                </RouterLink>
            </div>
        </div>
    </header>

    <!-- Top Navigation Breadcrumb -->
    <div class="bg-white border-b border-slate-200/80 py-2.5">
        <div class="max-w-7xl mx-auto px-4 sm:px-6 lg:px-8 flex items-center justify-between text-xs text-slate-500">
            <nav aria-label="Breadcrumb" class="flex items-center space-x-2">
                <RouterLink to="/" class="hover:text-blue-600 transition-colors">Trang chủ</RouterLink>
                <span>&rsaquo;</span>
                <span class="text-slate-800 font-semibold">Tính năng</span>
            </nav>
            <RouterLink to="/" class="text-blue-600 font-bold hover:underline flex items-center gap-1">
                <span>&larr; Về trang chủ</span>
            </RouterLink>
        </div>
    </div>

    <!-- ========================================================================= -->
    <!-- 1. HERO SECTION                                                           -->
    <!-- ========================================================================= -->
    <main>
    <section class="student-feature-hero shrink-0" aria-labelledby="features-hero-title">
        <div class="student-hero-inner">
            <div class="student-hero-copy">
                <span class="student-hero-label">TÍNH NĂNG NỔI BẬT</span>
                <h1 id="features-hero-title">Tính năng EasyConnect<br><span>Quản lý lớp học & Khảo thí trực tuyến</span></h1>
                <p class="student-hero-description">EasyConnect kết nối giáo viên và học sinh: quản lý lớp học, kho học liệu, giao bài tập, tổ chức kiểm tra trực tuyến có Authoritative Server Timer và đồng bộ an toàn với Google Drive cá nhân.</p>
                <div class="student-hero-benefits">
                                            <div class="student-hero-benefit"><span class="student-hero-icon green"><svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.3" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M9 5H5v16h14V5h-4M9 3h6v4H9V3Zm-1 11 3 3 5-6" /></svg>
</span><div><strong>Xem lịch học</strong><p>Không bỏ lỡ buổi học nào</p></div></div>
                                            <div class="student-hero-benefit"><span class="student-hero-icon rose"><svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.3" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="m16 3 5 5M3 21l5-1L21 7a2 2 0 0 0-5-5L3 15v6Z" /></svg>
</span><div><strong>Làm bài tập trực tuyến</strong><p>Nộp bài nhanh, dễ dàng</p></div></div>
                                            <div class="student-hero-benefit"><span class="student-hero-icon blue"><svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.3" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M5 20V12M12 20V4M19 20V8" /></svg>
</span><div><strong>Theo dõi kết quả học tập</strong><p>Biết rõ tiến bộ của bản thân</p></div></div>
                                            <div class="student-hero-benefit"><span class="student-hero-icon purple"><svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.3" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M3 7V5a2 2 0 0 1 2-2h5l2 3h7a2 2 0 0 1 2 2v11a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2V7Z" /></svg>
</span><div><strong>Tài liệu học tập phong phú</strong><p>Truy cập mọi lúc, mọi nơi</p></div></div>
                                    </div>
                <div class="student-hero-actions">
                    <RouterLink class="student-hero-primary" to="/hoc-sinh">Dành cho học sinh <span aria-hidden="true">&rarr;</span></RouterLink>
                    <RouterLink class="student-hero-secondary" to="/huong-dan/giao-vien">Dành cho giáo viên <span aria-hidden="true">&rarr;</span></RouterLink>
                </div>
            </div>
            <div class="student-hero-visual">
                <img class="student-hero-photo" src="/images/student-study-hero.webp" width="1536" height="1024" fetchpriority="high" alt="Học sinh Việt Nam ghi chép bài và học với laptop tại góc học tập sáng sủa">
                <div class="student-hero-cards" aria-label="Ví dụ minh họa các công cụ học tập">
                    <div class="student-demo-card schedule"><span class="student-hero-icon blue"><svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.3" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M9 5H5v16h14V5h-4M9 3h6v4H9V3Zm-1 11 3 3 5-6" /></svg>
</span><div><strong>Lịch học hôm nay</strong><p>08:00 – 09:30</p><b>Tiếng Anh – Unit 3</b><p>Phòng 201</p></div></div>
                    <div class="student-demo-card homework"><span class="student-hero-icon blue"><svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.3" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="m16 3 5 5M3 21l5-1L21 7a2 2 0 0 0-5-5L3 15v6Z" /></svg>
</span><div><strong>Bài tập cần nộp</strong><b>Unit 3 – Vocabulary</b><span class="student-demo-deadline">Hạn nộp: 15/10/2026</span></div></div>
                    <div class="student-demo-card result"><span class="student-hero-icon green"><svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.3" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M5 20V12M12 20V4M19 20V8" /></svg>
</span><div><strong>Kết quả kiểm tra</strong><b class="student-demo-score">9.0 <span aria-hidden="true">↗</span></b><p>Tiếng Anh – Unit 3</p></div></div>
                    <div class="student-demo-card materials"><span class="student-hero-icon purple"><svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.3" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M3 7V5a2 2 0 0 1 2-2h5l2 3h7a2 2 0 0 1 2 2v11a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2V7Z" /></svg>
</span><div><strong>Tài liệu học tập</strong><p>Giáo án, video, bài tập...</p></div></div>
                </div>
                <p class="student-demo-caption">Nội dung minh họa · Không phải dữ liệu học sinh</p>
            </div>
        </div>
    </section>

    <section class="ec-core shrink-0" id="tinh-nang-chinh" aria-labelledby="core-features-title">
    <div class="ec-core-container">
        <header class="ec-core-heading">
            <span class="ec-core-eyebrow">Các tính năng cốt lõi của EasyConnect</span>
            <h2 id="core-features-title">Quản lý dạy – học – kiểm tra dễ dàng <span>hơn mỗi ngày</span></h2>
            <p>EasyConnect giúp giáo viên và học sinh quản lý lớp học, chia sẻ tài liệu, giao – nộp bài, làm bài kiểm tra và theo dõi kết quả học tập một cách thuận tiện.</p>
        </header>
        <div class="ec-core-grid">
                            <article class="ec-core-card ec-core-blue">
                    <div class="ec-core-card-heading">
                        <span class="ec-core-number">01</span>
                        <span class="ec-core-icon"><svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.3" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M16 21v-2a4 4 0 0 0-4-4H6a4 4 0 0 0-4 4v2M16 3a4 4 0 0 1 0 8M22 21v-2a4 4 0 0 0-3-3.87M13 7a4 4 0 1 1-8 0 4 4 0 0 1 8 0" /></svg>
</span>
                        <h3>Quản lý lớp học</h3>
                    </div>
                    <p class="ec-core-description">Giáo viên tạo lớp, cấp mã tham gia, duyệt học sinh và quản lý thành viên. Học sinh tham gia lớp bằng mã do giáo viên cung cấp.</p>
                    <div class="ec-core-preview" role="group" aria-label="Lớp học của tôi — minh họa, dữ liệu mẫu">
                        <div class="ec-core-preview-heading"><strong>Lớp học của tôi</strong><span>Minh họa</span></div>
                                                                                <div class="ec-core-row"><span class="ec-core-row-icon" aria-hidden="true"><svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.3" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M16 21v-2a4 4 0 0 0-4-4H6a4 4 0 0 0-4 4v2M16 3a4 4 0 0 1 0 8M22 21v-2a4 4 0 0 0-3-3.87M13 7a4 4 0 1 1-8 0 4 4 0 0 1 8 0" /></svg>
</span><span>Lớp Tiếng Anh minh họa</span><small>Đang hoạt động</small></div>
                                                                                <div class="ec-core-row"><span class="ec-core-row-icon" aria-hidden="true"><svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.3" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M16 21v-2a4 4 0 0 0-4-4H6a4 4 0 0 0-4 4v2M16 3a4 4 0 0 1 0 8M22 21v-2a4 4 0 0 0-3-3.87M13 7a4 4 0 1 1-8 0 4 4 0 0 1 8 0" /></svg>
</span><span>Thành viên trong lớp</span><small>Duyệt tham gia</small></div>
                                                                                <div class="ec-core-row"><span class="ec-core-row-icon" aria-hidden="true"><svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.3" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M16 21v-2a4 4 0 0 0-4-4H6a4 4 0 0 0-4 4v2M16 3a4 4 0 0 1 0 8M22 21v-2a4 4 0 0 0-3-3.87M13 7a4 4 0 1 1-8 0 4 4 0 0 1 8 0" /></svg>
</span><span>Lớp đã lưu trữ</span><small>Có thể khôi phục</small></div>
                                            </div>
                </article>
                            <article class="ec-core-card ec-core-green">
                    <div class="ec-core-card-heading">
                        <span class="ec-core-number">02</span>
                        <span class="ec-core-icon"><svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.3" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="m16 3 5 5M3 21l5-1L21 7a2 2 0 0 0-5-5L3 15v6Z" /></svg>
</span>
                        <h3>Giao và thu bài tập</h3>
                    </div>
                    <p class="ec-core-description">Giáo viên giao bài có hạn nộp, chấm điểm và nhận xét. Học sinh nộp nội dung hoặc tệp đính kèm và xem phản hồi cho bài làm của mình.</p>
                    <div class="ec-core-preview" role="group" aria-label="Bài tập trong lớp — minh họa, dữ liệu mẫu">
                        <div class="ec-core-preview-heading"><strong>Bài tập trong lớp</strong><span>Minh họa</span></div>
                                                                                <div class="ec-core-row"><span class="ec-core-row-icon" aria-hidden="true"><svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.3" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="m16 3 5 5M3 21l5-1L21 7a2 2 0 0 0-5-5L3 15v6Z" /></svg>
</span><span>Bài luyện từ vựng</span><small>Có hạn nộp</small></div>
                                                                                <div class="ec-core-row"><span class="ec-core-row-icon" aria-hidden="true"><svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.3" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="m16 3 5 5M3 21l5-1L21 7a2 2 0 0 0-5-5L3 15v6Z" /></svg>
</span><span>Bài viết thực hành</span><small>Nộp văn bản / tệp</small></div>
                                                                                <div class="ec-core-row"><span class="ec-core-row-icon" aria-hidden="true"><svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.3" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="m16 3 5 5M3 21l5-1L21 7a2 2 0 0 0-5-5L3 15v6Z" /></svg>
</span><span>Phản hồi bài làm</span><small>Điểm và nhận xét</small></div>
                                            </div>
                </article>
                            <article class="ec-core-card ec-core-purple">
                    <div class="ec-core-card-heading">
                        <span class="ec-core-number">03</span>
                        <span class="ec-core-icon"><svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.3" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M9 5H5v16h14V5h-4M9 3h6v4H9V3Zm-1 11 3 3 5-6" /></svg>
</span>
                        <h3>Tổ chức kiểm tra trực tuyến</h3>
                    </div>
                    <p class="ec-core-description">Giáo viên tạo và giao đề kiểm tra cho lớp. Học sinh làm bài trong thời gian quy định; các câu hỏi khách quan được chấm tự động.</p>
                    <div class="ec-core-preview" role="group" aria-label="Minh họa câu hỏi một đáp án — minh họa, dữ liệu mẫu">
                        <div class="ec-core-preview-heading"><strong>Minh họa câu hỏi một đáp án</strong><span>Minh họa</span></div>
                                                                                <div class="ec-core-row"><span class="ec-core-row-icon" aria-hidden="true"><svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.3" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M9 5H5v16h14V5h-4M9 3h6v4H9V3Zm-1 11 3 3 5-6" /></svg>
</span><span>Choose the correct answer.</span></div>
                                                                                <div class="ec-core-row"><span class="ec-core-row-icon" aria-hidden="true"><svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.3" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M9 5H5v16h14V5h-4M9 3h6v4H9V3Zm-1 11 3 3 5-6" /></svg>
</span><span>She _____ to school every day.</span></div>
                                                                                <div class="ec-core-row"><span class="ec-core-row-icon" aria-hidden="true"><svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.3" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M9 5H5v16h14V5h-4M9 3h6v4H9V3Zm-1 11 3 3 5-6" /></svg>
</span><span>A. go   ·   B. goes   ·   C. going</span></div>
                                            </div>
                </article>
                            <article class="ec-core-card ec-core-orange">
                    <div class="ec-core-card-heading">
                        <span class="ec-core-number">04</span>
                        <span class="ec-core-icon"><svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.3" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M5 20V12M12 20V4M19 20V8" /></svg>
</span>
                        <h3>Theo dõi kết quả học tập</h3>
                    </div>
                    <p class="ec-core-description">Giáo viên xem bảng điểm bài tập và bài kiểm tra theo từng học sinh trong lớp. Học sinh xem kết quả bài làm và nhận xét được công bố.</p>
                    <div class="ec-core-preview" role="group" aria-label="Bảng điểm của lớp — minh họa, dữ liệu mẫu">
                        <div class="ec-core-preview-heading"><strong>Bảng điểm của lớp</strong><span>Minh họa</span></div>
                                                                                <div class="ec-core-row"><span class="ec-core-row-icon" aria-hidden="true"><svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.3" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M5 20V12M12 20V4M19 20V8" /></svg>
</span><span>Bài tập</span><small>Điểm và nhận xét</small></div>
                                                                                <div class="ec-core-row"><span class="ec-core-row-icon" aria-hidden="true"><svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.3" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M5 20V12M12 20V4M19 20V8" /></svg>
</span><span>Bài kiểm tra</span><small>Kết quả bài làm</small></div>
                                                                                <div class="ec-core-row"><span class="ec-core-row-icon" aria-hidden="true"><svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.3" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M5 20V12M12 20V4M19 20V8" /></svg>
</span><span>Theo từng học sinh</span><small>Tổng hợp trong lớp</small></div>
                                            </div>
                </article>
                            <article class="ec-core-card ec-core-pink">
                    <div class="ec-core-card-heading">
                        <span class="ec-core-number">05</span>
                        <span class="ec-core-icon"><svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.3" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M3 7V5a2 2 0 0 1 2-2h5l2 3h7a2 2 0 0 1 2 2v11a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2V7Z" /></svg>
</span>
                        <h3>Kho tài liệu học tập</h3>
                    </div>
                    <p class="ec-core-description">Giáo viên quản lý học liệu, biên soạn bài giảng và chia sẻ tài liệu vào lớp. Học sinh xem hoặc tải những nội dung được giáo viên xuất bản.</p>
                    <div class="ec-core-preview" role="group" aria-label="Tài liệu trong lớp — minh họa, dữ liệu mẫu">
                        <div class="ec-core-preview-heading"><strong>Tài liệu trong lớp</strong><span>Minh họa</span></div>
                                                                                <div class="ec-core-row"><span class="ec-core-row-icon" aria-hidden="true"><svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.3" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M3 7V5a2 2 0 0 1 2-2h5l2 3h7a2 2 0 0 1 2 2v11a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2V7Z" /></svg>
</span><span>Tài liệu từ vựng.pdf</span><small>Xem / tải tệp</small></div>
                                                                                <div class="ec-core-row"><span class="ec-core-row-icon" aria-hidden="true"><svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.3" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M3 7V5a2 2 0 0 1 2-2h5l2 3h7a2 2 0 0 1 2 2v11a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2V7Z" /></svg>
</span><span>Bài giảng minh họa</span><small>Đã xuất bản</small></div>
                                                                                <div class="ec-core-row"><span class="ec-core-row-icon" aria-hidden="true"><svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.3" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M3 7V5a2 2 0 0 1 2-2h5l2 3h7a2 2 0 0 1 2 2v11a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2V7Z" /></svg>
</span><span>Tài liệu thực hành.docx</span><small>Chia sẻ vào lớp</small></div>
                                            </div>
                </article>
                            <article class="ec-core-card ec-core-yellow">
                    <div class="ec-core-card-heading">
                        <span class="ec-core-number">06</span>
                        <span class="ec-core-icon"><svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.3" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M21 12a9 9 0 1 1-9-9M17 12a5 5 0 1 1-5-5m0 5 9-9m-5 0h5v5" /></svg>
</span>
                        <h3>Lộ trình học tập</h3>
                    </div>
                    <p class="ec-core-description">Giáo viên xây dựng lộ trình theo các chặng và ghi nhận tiến độ từng học sinh. Học sinh xem lộ trình học tập được chia sẻ trong lớp.</p>
                    <div class="ec-core-preview" role="group" aria-label="Các chặng trong lộ trình — minh họa, dữ liệu mẫu">
                        <div class="ec-core-preview-heading"><strong>Các chặng trong lộ trình</strong><span>Minh họa</span></div>
                                                                                <div class="ec-core-row"><span class="ec-core-row-icon" aria-hidden="true"><svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.3" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M21 12a9 9 0 1 1-9-9M17 12a5 5 0 1 1-5-5m0 5 9-9m-5 0h5v5" /></svg>
</span><span>01 · Kiến thức nền tảng</span><small>Hoàn thành</small></div>
                                                                                <div class="ec-core-row"><span class="ec-core-row-icon" aria-hidden="true"><svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.3" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M21 12a9 9 0 1 1-9-9M17 12a5 5 0 1 1-5-5m0 5 9-9m-5 0h5v5" /></svg>
</span><span>02 · Luyện tập vận dụng</span><small>Đang học</small></div>
                                                                                <div class="ec-core-row"><span class="ec-core-row-icon" aria-hidden="true"><svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.3" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M21 12a9 9 0 1 1-9-9M17 12a5 5 0 1 1-5-5m0 5 9-9m-5 0h5v5" /></svg>
</span><span>03 · Ôn tập tổng hợp</span><small>Chưa bắt đầu</small></div>
                                            </div>
                </article>
                            <article class="ec-core-card ec-core-teal">
                    <div class="ec-core-card-heading">
                        <span class="ec-core-number">07</span>
                        <span class="ec-core-icon"><svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.3" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M16 21v-2a4 4 0 0 0-4-4H6a4 4 0 0 0-4 4v2M16 3a4 4 0 0 1 0 8M22 21v-2a4 4 0 0 0-3-3.87M13 7a4 4 0 1 1-8 0 4 4 0 0 1 8 0" /></svg>
</span>
                        <h3>Trao đổi trong lớp học</h3>
                    </div>
                    <p class="ec-core-description">Giáo viên và học sinh đăng bài, trao đổi nội dung và chia sẻ tệp trên bảng tin lớp. Nội dung chỉ được truy cập theo quyền thành viên lớp học.</p>
                    <div class="ec-core-preview" role="group" aria-label="Bảng tin lớp học — minh họa, dữ liệu mẫu">
                        <div class="ec-core-preview-heading"><strong>Bảng tin lớp học</strong><span>Minh họa</span></div>
                                                                                <div class="ec-core-row"><span class="ec-core-row-icon" aria-hidden="true"><svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.3" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M16 21v-2a4 4 0 0 0-4-4H6a4 4 0 0 0-4 4v2M16 3a4 4 0 0 1 0 8M22 21v-2a4 4 0 0 0-3-3.87M13 7a4 4 0 1 1-8 0 4 4 0 0 1 8 0" /></svg>
</span><span>Giáo viên</span><small>Nội dung ôn tập của lớp</small></div>
                                                                                <div class="ec-core-row"><span class="ec-core-row-icon" aria-hidden="true"><svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.3" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M16 21v-2a4 4 0 0 0-4-4H6a4 4 0 0 0-4 4v2M16 3a4 4 0 0 1 0 8M22 21v-2a4 4 0 0 0-3-3.87M13 7a4 4 0 1 1-8 0 4 4 0 0 1 8 0" /></svg>
</span><span>Tệp đính kèm</span><small>Tài liệu được chia sẻ</small></div>
                                                                                <div class="ec-core-row"><span class="ec-core-row-icon" aria-hidden="true"><svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.3" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M16 21v-2a4 4 0 0 0-4-4H6a4 4 0 0 0-4 4v2M16 3a4 4 0 0 1 0 8M22 21v-2a4 4 0 0 0-3-3.87M13 7a4 4 0 1 1-8 0 4 4 0 0 1 8 0" /></svg>
</span><span>Học sinh</span><small>Trao đổi về bài học</small></div>
                                            </div>
                </article>
                            <article class="ec-core-card ec-core-magenta">
                    <div class="ec-core-card-heading">
                        <span class="ec-core-number">08</span>
                        <span class="ec-core-icon"><svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.3" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M9 5H5v16h14V5h-4M9 3h6v4H9V3Zm-1 11 3 3 5-6" /></svg>
</span>
                        <h3>Ngân hàng câu hỏi</h3>
                    </div>
                    <p class="ec-core-description">Giáo viên quản lý câu hỏi cá nhân và sử dụng để xây dựng đề kiểm tra. Công cụ nhập đề hỗ trợ rà soát nội dung và xác nhận đáp án trước khi lưu.</p>
                    <div class="ec-core-preview" role="group" aria-label="Kho câu hỏi của giáo viên — minh họa, dữ liệu mẫu">
                        <div class="ec-core-preview-heading"><strong>Kho câu hỏi của giáo viên</strong><span>Minh họa</span></div>
                                                                                <div class="ec-core-row"><span class="ec-core-row-icon" aria-hidden="true"><svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.3" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M9 5H5v16h14V5h-4M9 3h6v4H9V3Zm-1 11 3 3 5-6" /></svg>
</span><span>Câu hỏi cá nhân</span><small>Quản lý theo bộ</small></div>
                                                                                <div class="ec-core-row"><span class="ec-core-row-icon" aria-hidden="true"><svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.3" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M9 5H5v16h14V5h-4M9 3h6v4H9V3Zm-1 11 3 3 5-6" /></svg>
</span><span>Nhập đề từ tài liệu</span><small>Rà soát nội dung</small></div>
                                                                                <div class="ec-core-row"><span class="ec-core-row-icon" aria-hidden="true"><svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.3" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M9 5H5v16h14V5h-4M9 3h6v4H9V3Zm-1 11 3 3 5-6" /></svg>
</span><span>Đáp án câu hỏi</span><small>Giáo viên xác nhận</small></div>
                                            </div>
                </article>
                    </div>
        <p class="ec-core-note">Các giao diện trên là minh họa với dữ liệu mẫu, không phải thông tin học sinh hoặc kết quả thực tế.</p>
    </div>
</section>

    <!-- ========================================================================= -->
    <!-- 2B. SECTION: LÀM CHỦ DỮ LIỆU CÁ NHÂN & GOOGLE DRIVE SYNC                  -->
    <!-- ========================================================================= -->
    <section class="shrink-0 py-16 sm:py-24 bg-gradient-to-b from-white via-slate-50/70 to-blue-50/30 border-t border-slate-200/80 relative overflow-hidden" id="lam-chu-du-lieu">
        <!-- Decorative blur element -->
        <div class="absolute top-1/2 left-0 -translate-y-1/2 w-80 h-80 bg-blue-100/40 rounded-full blur-3xl pointer-events-none" aria-hidden="true"></div>
        <div class="absolute bottom-0 right-0 w-80 h-80 bg-indigo-100/30 rounded-full blur-3xl pointer-events-none" aria-hidden="true"></div>

        <div class="max-w-7xl mx-auto px-4 sm:px-6 lg:px-8 relative z-10">
            <!-- Section Header -->
            <div class="text-center max-w-3xl mx-auto mb-14">
                <div class="inline-flex items-center gap-2 px-3 py-1.5 rounded-full bg-blue-100/90 border border-blue-200 text-blue-700 text-xs font-bold uppercase tracking-wider mb-4">
                    <svg class="w-3.5 h-3.5 text-blue-600" viewBox="0 0 24 24" fill="currentColor"><path d="M19.35 10.04C18.67 6.59 15.64 4 12 4 9.11 4 6.6 5.64 5.35 8.04 2.34 8.36 0 10.91 0 14c0 3.31 2.69 6 6 6h13c2.76 0 5-2.24 5-5 0-2.64-2.05-4.78-4.65-4.96z"/></svg>
                    <span>LÀM CHỦ DỮ LIỆU CÁ NHÂN & GOOGLE DRIVE</span>
                </div>
                <h2 class="text-3xl sm:text-4xl font-extrabold text-slate-900 tracking-tight leading-tight mb-4">
                    Không chỉ sử dụng – Bạn thực sự làm chủ dữ liệu của mình.
                </h2>
                <p class="text-base sm:text-lg text-slate-600 leading-relaxed">
                    EasyConnect đề cao quyền kiểm soát dữ liệu của người dùng. Với khả năng kết nối Google Drive cá nhân, dữ liệu có thể được đồng bộ và lưu giữ trong không gian lưu trữ do chính bạn quản lý.
                </p>
            </div>

            <!-- Flow Diagram: EasyConnect → Google Drive Cá Nhân -->
            <div class="mb-16 bg-white rounded-3xl p-6 sm:p-8 lg:p-10 border border-slate-200/90 shadow-md">
                <div class="text-center max-w-xl mx-auto mb-8">
                    <div class="text-xs font-bold text-blue-600 uppercase tracking-wider mb-1">MÔ HÌNH LUỒNG DỮ LIỆU TRỰC QUAN</div>
                    <h3 class="text-lg sm:text-xl font-extrabold text-slate-900">Luồng đồng bộ EasyConnect &rarr; Google Drive cá nhân</h3>
                    <p class="text-xs sm:text-sm text-slate-500 mt-1">Dữ liệu được tổ chức phân cấp khoa học và lưu trữ trực tiếp trong Google Drive của người dùng</p>
                </div>

                <div class="grid grid-cols-1 lg:grid-cols-12 gap-6 items-center">
                    <!-- Step 1: EasyConnect Platform -->
                    <div class="lg:col-span-5 bg-gradient-to-br from-blue-50/90 to-indigo-50/50 rounded-2xl p-5 sm:p-6 border border-blue-100 shadow-xs">
                        <div class="flex items-center gap-3 mb-4">
                            <div class="w-12 h-12 rounded-xl bg-blue-600 text-white flex items-center justify-center font-black text-lg shadow-sm">
                                EC
                            </div>
                            <div>
                                <div class="text-xs font-bold text-blue-600 uppercase">Hệ thống nguồn</div>
                                <h4 class="text-base font-extrabold text-slate-900">EasyConnect Platform</h4>
                            </div>
                        </div>
                        <p class="text-xs text-slate-600 mb-4 leading-relaxed">
                            Môi trường giảng dạy và khảo thí trực tuyến, nơi giáo viên khởi tạo và quản lý quá trình học tập.
                        </p>
                        <div class="space-y-2 text-xs font-medium text-slate-700">
                            <div class="flex items-center gap-2 p-2 rounded-xl bg-white border border-blue-100/70">
                                <span class="text-blue-600 font-bold">📁</span>
                                <span>Kho học liệu & tài liệu bài học</span>
                            </div>
                            <div class="flex items-center gap-2 p-2 rounded-xl bg-white border border-blue-100/70">
                                <span class="text-indigo-600 font-bold">📝</span>
                                <span>Ngân hàng câu hỏi & đề kiểm tra</span>
                            </div>
                            <div class="flex items-center gap-2 p-2 rounded-xl bg-white border border-blue-100/70">
                                <span class="text-emerald-600 font-bold">📊</span>
                                <span>Metadata lớp học & bảng điểm tổng hợp</span>
                            </div>
                        </div>
                    </div>

                    <!-- Flow Connector / Protocol -->
                    <div class="lg:col-span-2 flex flex-col items-center justify-center py-2 text-center">
                        <div class="hidden lg:flex items-center justify-center w-full relative">
                            <div class="h-0.5 w-full bg-gradient-to-r from-blue-400 to-emerald-400"></div>
                            <div class="absolute w-10 h-10 rounded-full bg-white border-2 border-blue-600 flex items-center justify-center shadow-md">
                                <svg class="w-5 h-5 text-blue-600" fill="none" stroke="currentColor" viewBox="0 0 24 24"><path stroke-linecap="round" stroke-linejoin="round" stroke-width="2.5" d="M14 5l7 7m0 0l-7 7m7-7H3"/></svg>
                            </div>
                        </div>
                        <div class="lg:hidden flex items-center justify-center my-2">
                            <div class="w-10 h-10 rounded-full bg-white border-2 border-blue-600 flex items-center justify-center shadow-md">
                                <svg class="w-5 h-5 text-blue-600" fill="none" stroke="currentColor" viewBox="0 0 24 24"><path stroke-linecap="round" stroke-linejoin="round" stroke-width="2.5" d="M19 14l-7 7m0 0l-7-7m7 7V3"/></svg>
                            </div>
                        </div>
                        <div class="mt-2 px-3 py-1.5 rounded-full bg-slate-100 border border-slate-200 text-[11px] font-bold text-slate-700">
                            OAuth 2.0 (drive.file)
                        </div>
                        <div class="text-[10px] text-slate-500 mt-1">Ủy quyền bảo mật an toàn</div>
                    </div>

                    <!-- Step 2: Google Drive Cá Nhân -->
                    <div class="lg:col-span-5 bg-gradient-to-br from-emerald-50/90 to-teal-50/40 rounded-2xl p-5 sm:p-6 border border-emerald-100 shadow-xs">
                        <div class="flex items-center gap-3 mb-4">
                            <div class="w-12 h-12 rounded-xl bg-emerald-600 text-white flex items-center justify-center text-xl shadow-sm">
                                <svg class="w-6 h-6" viewBox="0 0 24 24" fill="currentColor"><path d="M19.35 10.04C18.67 6.59 15.64 4 12 4 9.11 4 6.6 5.64 5.35 8.04 2.34 8.36 0 10.91 0 14c0 3.31 2.69 6 6 6h13c2.76 0 5-2.24 5-5 0-2.64-2.05-4.78-4.65-4.96z"/></svg>
                            </div>
                            <div>
                                <div class="text-xs font-bold text-emerald-600 uppercase">Không gian của bạn</div>
                                <h4 class="text-base font-extrabold text-slate-900">Google Drive Cá Nhân</h4>
                            </div>
                        </div>
                        <p class="text-xs text-slate-600 mb-4 leading-relaxed">
                            Cấu trúc thư mục được đồng bộ phân cấp tự động, do chính bạn toàn quyền sở hữu và truy cập.
                        </p>
                        <div class="space-y-2 text-xs font-mono text-slate-700">
                            <div class="p-2 rounded-xl bg-white border border-emerald-100/70 whitespace-normal break-words">
                                <span class="text-emerald-700 font-bold">📁 My Drive / EasyConnect</span>
                            </div>
                            <div class="p-2 rounded-xl bg-white border border-emerald-100/70 pl-6 whitespace-normal break-words text-slate-600">
                                ├── 📁 Classes / CLASS_{ID} (Materials, Exams)
                            </div>
                            <div class="p-2 rounded-xl bg-white border border-emerald-100/70 pl-6 whitespace-normal break-words text-slate-600">
                                ├── 📁 My Content & manifests (Bản sao lưu)
                            </div>
                        </div>
                    </div>
                </div>

                <!-- Transparency Note on Data Boundary -->
                <div class="mt-6 pt-5 border-t border-slate-100 grid grid-cols-1 sm:grid-cols-2 gap-4 text-xs">
                    <div class="p-3.5 rounded-xl bg-blue-50/70 border border-blue-100 flex items-start gap-2.5">
                        <span class="text-base shrink-0">✅</span>
                        <div>
                            <span class="font-bold text-blue-900">Dữ liệu đồng bộ & sao lưu cá nhân:</span>
                            <p class="text-slate-600 mt-0.5">Tài liệu giảng dạy, giáo án, tệp đính kèm bảng tin và bản sao lưu cấu trúc dữ liệu JSON được lưu trực tiếp trên Google Drive của bạn.</p>
                        </div>
                    </div>
                    <div class="p-3.5 rounded-xl bg-slate-50 border border-slate-200/80 flex items-start gap-2.5">
                        <span class="text-base shrink-0">🔒</span>
                        <div>
                            <span class="font-bold text-slate-900">Dữ liệu bảo mật máy chủ (Server-authoritative):</span>
                            <p class="text-slate-600 mt-0.5">Bài làm của học sinh, đồng hồ đếm giờ làm bài thi và snapshot đề thi được bảo vệ trên hệ thống để đảm bảo tính khách quan và chống gian lận.</p>
                        </div>
                    </div>
                </div>
            </div>

            <!-- The 4 Core Benefit Groups -->
            <div class="grid grid-cols-1 md:grid-cols-2 gap-6 sm:gap-8">
                <!-- Group 1: Đồng bộ dữ liệu với Google Drive cá nhân -->
                <div class="bg-white rounded-3xl p-7 border border-slate-200/90 shadow-xs hover:shadow-lg hover:border-blue-300 transition-all flex flex-col justify-between group">
                    <div>
                        <div class="flex items-center justify-between mb-5">
                            <div class="w-12 h-12 rounded-2xl bg-blue-50 text-blue-600 flex items-center justify-center group-hover:scale-105 transition-transform">
                                <svg class="w-6 h-6" viewBox="0 0 24 24" fill="currentColor"><path d="M19.35 10.04C18.67 6.59 15.64 4 12 4 9.11 4 6.6 5.64 5.35 8.04 2.34 8.36 0 10.91 0 14c0 3.31 2.69 6 6 6h13c2.76 0 5-2.24 5-5 0-2.64-2.05-4.78-4.65-4.96z"/></svg>
                            </div>
                            <span class="px-3 py-1 rounded-full bg-emerald-100 text-emerald-700 text-xs font-bold flex items-center gap-1">
                                <span class="w-1.5 h-1.5 rounded-full bg-emerald-500"></span>
                                Sẵn sàng hoạt động
                            </span>
                        </div>
                        <h3 class="text-lg sm:text-xl font-bold text-slate-900 mb-2.5">
                            1. Đồng bộ dữ liệu với Google Drive cá nhân
                        </h3>
                        <p class="text-sm text-slate-600 leading-relaxed mb-4">
                            EasyConnect tự động tổ chức cấu trúc thư mục phân cấp rõ ràng trên tài khoản Google Drive của chính bạn. Toàn bộ tài liệu bài giảng, giáo án, tệp đính kèm bảng tin lớp học được lưu giữ an toàn mà không phụ thuộc vào hạ tầng lưu trữ cục bộ của bên thứ ba.
                        </p>
                    </div>
                    <div class="pt-4 border-t border-slate-100 space-y-1.5 text-xs text-slate-600">
                        <div class="flex items-center gap-2">
                            <svg class="w-4 h-4 text-emerald-500 shrink-0" fill="currentColor" viewBox="0 0 20 20"><path fill-rule="evenodd" d="M16.707 5.293a1 1 0 010 1.414l-8 8a1 1 0 01-1.414 0l-4-4a1 1 0 011.414-1.414L8 12.586l7.293-7.293a1 1 0 011.414 0z" clip-rule="evenodd"/></svg>
                            <span>Tổ chức theo cây thư mục Lớp học & Kho học liệu riêng biệt</span>
                        </div>
                        <div class="flex items-center gap-2">
                            <svg class="w-4 h-4 text-emerald-500 shrink-0" fill="currentColor" viewBox="0 0 20 20"><path fill-rule="evenodd" d="M16.707 5.293a1 1 0 010 1.414l-8 8a1 1 0 01-1.414 0l-4-4a1 1 0 011.414-1.414L8 12.586l7.293-7.293a1 1 0 011.414 0z" clip-rule="evenodd"/></svg>
                            <span>Dữ liệu thuộc quyền sở hữu của tài khoản Google của bạn</span>
                        </div>
                    </div>
                </div>

                <!-- Group 2: Chủ động quản lý các bản sao lưu -->
                <div class="bg-white rounded-3xl p-7 border border-slate-200/90 shadow-xs hover:shadow-lg hover:border-indigo-300 transition-all flex flex-col justify-between group">
                    <div>
                        <div class="flex items-center justify-between mb-5">
                            <div class="w-12 h-12 rounded-2xl bg-indigo-50 text-indigo-600 flex items-center justify-center group-hover:scale-105 transition-transform">
                                <svg class="w-6 h-6" fill="none" stroke="currentColor" viewBox="0 0 24 24"><path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M8 7H5a2 2 0 00-2 2v9a2 2 0 002 2h14a2 2 0 002-2V9a2 2 0 00-2-2h-3m-1 4l-3 3m0 0l-3-3m3 3V4"/></svg>
                            </div>
                            <span class="px-3 py-1 rounded-full bg-emerald-100 text-emerald-700 text-xs font-bold flex items-center gap-1">
                                <span class="w-1.5 h-1.5 rounded-full bg-emerald-500"></span>
                                Sẵn sàng hoạt động
                            </span>
                        </div>
                        <h3 class="text-lg sm:text-xl font-bold text-slate-900 mb-2.5">
                            2. Chủ động quản lý các bản sao lưu
                        </h3>
                        <p class="text-sm text-slate-600 leading-relaxed mb-4">
                            Không lo thất lạc dữ liệu giảng dạy. Hệ thống cung cấp cơ chế xuất bản sao lưu có cấu trúc JSON manifest chi tiết cho từng lớp học, danh sách học sinh, bài tập và bộ đề kiểm tra, lưu giữ độc lập trong thư mục sao lưu Google Drive của bạn.
                        </p>
                    </div>
                    <div class="pt-4 border-t border-slate-100 space-y-1.5 text-xs text-slate-600">
                        <div class="flex items-center gap-2">
                            <svg class="w-4 h-4 text-emerald-500 shrink-0" fill="currentColor" viewBox="0 0 20 20"><path fill-rule="evenodd" d="M16.707 5.293a1 1 0 010 1.414l-8 8a1 1 0 01-1.414 0l-4-4a1 1 0 011.414-1.414L8 12.586l7.293-7.293a1 1 0 011.414 0z" clip-rule="evenodd"/></svg>
                            <span>Sao lưu dữ liệu học tập có cấu trúc chuẩn hóa</span>
                        </div>
                        <div class="flex items-center gap-2">
                            <svg class="w-4 h-4 text-emerald-500 shrink-0" fill="currentColor" viewBox="0 0 20 20"><path fill-rule="evenodd" d="M16.707 5.293a1 1 0 010 1.414l-8 8a1 1 0 01-1.414 0l-4-4a1 1 0 011.414-1.414L8 12.586l7.293-7.293a1 1 0 011.414 0z" clip-rule="evenodd"/></svg>
                            <span>Dễ dàng tải về, đối soát và lưu trữ an toàn</span>
                        </div>
                    </div>
                </div>

                <!-- Group 3: Bảo vệ dữ liệu và quyền riêng tư -->
                <div class="bg-white rounded-3xl p-7 border border-slate-200/90 shadow-xs hover:shadow-lg hover:border-emerald-300 transition-all flex flex-col justify-between group">
                    <div>
                        <div class="flex items-center justify-between mb-5">
                            <div class="w-12 h-12 rounded-2xl bg-emerald-50 text-emerald-600 flex items-center justify-center group-hover:scale-105 transition-transform">
                                <svg class="w-6 h-6" fill="none" stroke="currentColor" viewBox="0 0 24 24"><path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M9 12l2 2 4-4m5.618-4.016A11.955 11.955 0 0112 2.944a11.955 11.955 0 01-8.618 3.04A12.02 12.02 0 003 9c0 5.591 3.824 10.29 9 11.622 5.176-1.332 9-6.03 9-11.622 0-1.042-.133-2.052-.382-3.016z"/></svg>
                            </div>
                            <span class="px-3 py-1 rounded-full bg-blue-100 text-blue-700 text-xs font-bold flex items-center gap-1">
                                <span class="w-1.5 h-1.5 rounded-full bg-blue-600"></span>
                                Bảo mật cao nhất
                            </span>
                        </div>
                        <h3 class="text-lg sm:text-xl font-bold text-slate-900 mb-2.5">
                            3. Bảo vệ dữ liệu và quyền riêng tư
                        </h3>
                        <p class="text-sm text-slate-600 leading-relaxed mb-4">
                            EasyConnect cam kết tuân thủ nghiêm ngặt nguyên tắc tối thiểu hóa quyền truy cập: ứng dụng chỉ yêu cầu quyền hạn chế <code>drive.file</code>, nghĩa là chỉ đọc và ghi các tệp do chính EasyConnect tạo ra. Hệ thống không có quyền và không bao giờ đọc bất kỳ tệp cá nhân nào khác trên Google Drive của bạn.
                        </p>
                    </div>
                    <div class="pt-4 border-t border-slate-100 space-y-1.5 text-xs text-slate-600">
                        <div class="flex items-center gap-2">
                            <svg class="w-4 h-4 text-emerald-500 shrink-0" fill="currentColor" viewBox="0 0 20 20"><path fill-rule="evenodd" d="M16.707 5.293a1 1 0 010 1.414l-8 8a1 1 0 01-1.414 0l-4-4a1 1 0 011.414-1.414L8 12.586l7.293-7.293a1 1 0 011.414 0z" clip-rule="evenodd"/></svg>
                            <span>Tuyệt đối không truy cập file cá nhân ngoài thư mục EasyConnect</span>
                        </div>
                        <div class="flex items-center gap-2">
                            <svg class="w-4 h-4 text-emerald-500 shrink-0" fill="currentColor" viewBox="0 0 20 20"><path fill-rule="evenodd" d="M16.707 5.293a1 1 0 010 1.414l-8 8a1 1 0 01-1.414 0l-4-4a1 1 0 011.414-1.414L8 12.586l7.293-7.293a1 1 0 011.414 0z" clip-rule="evenodd"/></svg>
                            <span>Có thể ngắt kết nối hoặc thu hồi quyền truy cập bất cứ lúc nào</span>
                        </div>
                    </div>
                </div>

                <!-- Group 4: Theo dõi trạng thái & Khôi phục dữ liệu -->
                <div class="bg-white rounded-3xl p-7 border border-slate-200/90 shadow-xs hover:shadow-lg hover:border-amber-300 transition-all flex flex-col justify-between group">
                    <div>
                        <div class="flex items-center justify-between mb-5">
                            <div class="w-12 h-12 rounded-2xl bg-amber-50 text-amber-600 flex items-center justify-center group-hover:scale-105 transition-transform">
                                <svg class="w-6 h-6" fill="none" stroke="currentColor" viewBox="0 0 24 24"><path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M9 5H7a2 2 0 00-2 2v12a2 2 0 002 2h10a2 2 0 002-2V7a2 2 0 00-2-2h-2M9 5a2 2 0 002 2h2a2 2 0 002-2M9 5a2 2 0 012-2h2a2 2 0 012 2m-6 9l2 2 4-4"/></svg>
                            </div>
                            <div class="flex items-center gap-1.5 flex-wrap justify-end">
                                <span class="px-2.5 py-0.5 rounded-full bg-emerald-100 text-emerald-700 text-[11px] font-bold">
                                    Nhật ký: Đã sẵn sàng
                                </span>
                                <span class="px-2.5 py-0.5 rounded-full bg-amber-100 text-amber-800 text-[11px] font-bold">
                                    Khôi phục: Đang hoàn thiện
                                </span>
                            </div>
                        </div>
                        <h3 class="text-lg sm:text-xl font-bold text-slate-900 mb-2.5">
                            4. Theo dõi trạng thái đồng bộ và chủ động khôi phục dữ liệu
                        </h3>
                        <p class="text-sm text-slate-600 leading-relaxed mb-4">
                            Dễ dàng theo dõi nhật ký đồng bộ chi tiết trong trang Cài đặt: kiểm soát số lượng tệp đã đồng bộ thành công, checkpoint từng lớp học và tổng hợp master manifest. Tính năng tự động khôi phục một chạm từ Google Drive vào hệ thống đang được hoàn thiện theo lộ trình kỹ thuật để đảm bảo an toàn toàn vẹn dữ liệu trước khi công bố.
                        </p>
                    </div>
                    <div class="pt-4 border-t border-slate-100 space-y-1.5 text-xs text-slate-600">
                        <div class="flex items-center gap-2">
                            <svg class="w-4 h-4 text-emerald-500 shrink-0" fill="currentColor" viewBox="0 0 20 20"><path fill-rule="evenodd" d="M16.707 5.293a1 1 0 010 1.414l-8 8a1 1 0 01-1.414 0l-4-4a1 1 0 011.414-1.414L8 12.586l7.293-7.293a1 1 0 011.414 0z" clip-rule="evenodd"/></svg>
                            <span>Theo dõi tiến trình đồng bộ thời gian thực với mã checkpoint</span>
                        </div>
                        <div class="flex items-center gap-2 text-slate-500">
                            <span class="w-4 h-4 rounded-full bg-amber-100 text-amber-700 flex items-center justify-center text-[10px] font-bold shrink-0">⏳</span>
                            <span>Khôi phục tự động một chạm: Đang hoàn thiện theo lộ trình (Roadmap)</span>
                        </div>
                    </div>
                </div>
            </div>
        </div>
    </section>

    <!-- ========================================================================= -->
    <!-- 3. SECTION: EASYCONNECT LÀ GÌ? (FLOW DIAGRAM)                             -->
    <!-- ========================================================================= -->

    <!-- ========================================================================= -->
    <!-- 6. FINAL CTA BANNER                                                       -->
    <!-- ========================================================================= -->
    <section class="shrink-0 py-12 sm:py-16 lg:py-20 bg-white">
        <div class="max-w-7xl mx-auto px-4 sm:px-6 lg:px-8">
            <div class="relative rounded-[28px] sm:rounded-[36px] bg-gradient-to-r from-blue-600 via-blue-600 to-[#1e65e6] p-8 sm:p-12 lg:p-16 text-white overflow-hidden shadow-xl shadow-blue-600/20">

                <!-- Background decorative elements -->
                <div class="absolute -top-12 -left-12 w-64 h-64 bg-white/10 rounded-full blur-2xl pointer-events-none" aria-hidden="true"></div>
                <div class="absolute top-8 left-12 sm:left-24 text-white/30 pointer-events-none" aria-hidden="true">
                    <svg class="w-10 h-10 transform -rotate-12" fill="none" stroke="currentColor" viewBox="0 0 24 24"><path stroke-linecap="round" stroke-linejoin="round" stroke-width="1.5" d="M12 19l9 2-9-18-9 18 9-2zm0 0v-8"/></svg>
                </div>

                <div class="relative z-10 grid grid-cols-1 lg:grid-cols-12 gap-8 items-center">
                    <!-- Text and button -->
                    <div class="lg:col-span-8 text-center lg:text-left">
                        <h2 class="text-2xl sm:text-4xl lg:text-5xl font-extrabold tracking-tight mb-4 text-white leading-tight">
                            Thông tin học tập, luôn trong tầm tay.
                        </h2>
                        <p class="text-sm sm:text-base text-blue-100 max-w-xl mx-auto lg:mx-0 mb-8 leading-relaxed">
                                                            Một nền tảng độc lập để giáo viên tổ chức lớp học và học sinh chủ động học tập.
                                                    </p>
                        <div>
                            <RouterLink to="/login" class="inline-flex items-center justify-center px-6 py-3.5 rounded-xl font-bold text-sm sm:text-base text-blue-600 bg-white hover:bg-blue-50 transition-all shadow-md hover:scale-[1.02] focus:outline-none focus-visible:ring-2 focus-visible:ring-white">
                                <span>Kết nối ngay</span>
                                <span class="ml-1.5">&rarr;</span>
                            </RouterLink>
                        </div>
                    </div>

                    <!-- Students Illustration on the Right -->
                    <div class="lg:col-span-4 flex justify-center lg:justify-end">
                        <img src="/images/cta-students.webp"
                            alt="Học sinh sử dụng EasyConnect trên điện thoại thông minh"
                            class="w-56 sm:w-64 lg:w-72 h-auto object-contain drop-shadow-md select-none pointer-events-none"
                            loading="lazy"
                            width="288"
                            height="180">
                    </div>
                </div>

            </div>
        </div>
    </section>

    <!-- ========================================================================= -->
    <!-- 7. FOOTER                                                                 -->
    <!-- ========================================================================= -->
    </main>
    <HomeFooter />
  </div>
</template>

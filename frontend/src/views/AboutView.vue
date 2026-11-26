<script setup lang="ts">
import { ref } from 'vue'

const mobileMenuOpen = ref(false)
</script>

<template>
  <div class="ec-public-copy text-slate-700">
    <!-- Sticky Modern Header -->
    <header class="bg-white/95 backdrop-blur-md border-b border-slate-200/80 sticky top-0 z-50 transition-all duration-200" @keydown.esc="mobileMenuOpen = false">
        <div class="max-w-7xl mx-auto px-4 sm:px-6 lg:px-8 h-16 sm:h-20 flex items-center justify-between gap-1">
            <!-- Brand Logo -->
            <RouterLink to="/" class="flex items-center gap-3 group focus:outline-none focus-visible:ring-2 focus-visible:ring-blue-600 rounded-xl" aria-label="EasyConnect - Trang chủ">
                <img src="/images/logo-ui.webp" alt="EasyConnect Logo" class="h-9 sm:h-10 w-auto object-contain transition-transform group-hover:scale-105" width="40" height="40">
                <div class="flex flex-col">
                    <span class="text-xl sm:text-2xl font-black text-slate-900 tracking-tight leading-none">EasyConnect</span>
                    <span class="text-[9px] sm:text-[10px] font-bold text-blue-600 tracking-wider uppercase mt-1">KẾT NỐI GIÁO VIÊN – HỌC SINH</span>
                </div>
            </RouterLink>

            <!-- Desktop Navigation Menu -->
            <nav class="hidden lg:flex items-center space-x-7 text-sm font-semibold text-slate-600" aria-label="Điều hướng chính">
                <RouterLink to="/" class="hover:text-blue-600 transition-colors py-1">Trang chủ</RouterLink>
                <RouterLink to="/gioi-thieu" class="text-blue-600 font-bold py-1 relative after:absolute after:bottom-0 after:left-0 after:w-full after:h-0.5 after:bg-blue-600 after:rounded-full">Giới thiệu</RouterLink>
                <a href="#features" class="hover:text-blue-600 transition-colors py-1">Tính năng</a>
                <a href="#workflow" class="hover:text-blue-600 transition-colors py-1">Quy trình</a>
                <a href="#architecture" class="hover:text-blue-600 transition-colors py-1">Kiến trúc</a>
                <RouterLink to="/huong-dan" class="hover:text-blue-600 transition-colors py-1">Hướng dẫn</RouterLink>
                <RouterLink to="/support" class="hover:text-blue-600 transition-colors py-1">Liên hệ</RouterLink>
            </nav>

            <!-- Desktop CTA Actions -->
            <div class="hidden lg:flex items-center space-x-3.5">
                                    <RouterLink to="/login"
                       class="inline-flex items-center px-5 py-2.5 text-sm font-bold rounded-xl text-white bg-blue-600 hover:bg-blue-700 active:bg-blue-800 transition-all shadow-md shadow-blue-500/20 hover:shadow-lg hover:shadow-blue-500/30 transform hover:-translate-y-0.5 focus:outline-none focus-visible:ring-2 focus-visible:ring-blue-600">
                        <span>Đăng nhập hệ thống</span>
                        <svg class="w-4 h-4 ml-1.5" fill="none" stroke="currentColor" viewBox="0 0 24 24"><path stroke-linecap="round" stroke-linejoin="round" stroke-width="2.5" d="M14 5l7 7m0 0l-7 7m7-7H3"/></svg>
                    </RouterLink>
                            </div>

            <!-- Mobile Hamburger Button -->
            <div class="flex items-center space-x-2 lg:hidden">
                                    <RouterLink to="/login" class="inline-flex items-center px-3 py-1.5 text-xs font-semibold rounded-xl text-blue-600 bg-blue-50 border border-blue-200">
                        Đăng nhập
                    </RouterLink>
                                <button type="button"
                        @click="mobileMenuOpen = !mobileMenuOpen"
                        class="min-h-[44px] min-w-[44px] p-2 rounded-xl text-slate-600 hover:text-blue-600 hover:bg-slate-100 focus:outline-none focus-visible:ring-2 focus-visible:ring-blue-600"
                        aria-label="Mở menu điều hướng"
                        :aria-expanded="mobileMenuOpen"
                        aria-controls="mobile-menu">
                    <svg v-if="!mobileMenuOpen" class="w-6 h-6" fill="none" stroke="currentColor" viewBox="0 0 24 24"><path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M4 6h16M4 12h16M4 18h16"/></svg>
                    <svg v-else class="w-6 h-6" fill="none" stroke="currentColor" viewBox="0 0 24 24"><path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M6 18L18 6M6 6l12 12"/></svg>
                </button>
            </div>
        </div>

        <!-- Mobile Menu Drawer -->
        <div v-show="mobileMenuOpen" id="mobile-menu" class="lg:hidden border-b border-slate-200 bg-white px-5 pt-3 pb-6 shadow-xl transition-all">
            <nav class="flex flex-col space-y-2 text-base font-semibold text-slate-700" aria-label="Menu di động">
                <RouterLink to="/" class="py-2.5 px-3 rounded-xl hover:bg-slate-50 transition-colors">Trang chủ</RouterLink>
                <RouterLink to="/gioi-thieu" class="text-blue-600 py-2.5 px-3 rounded-xl bg-blue-50 font-bold">Giới thiệu</RouterLink>
                <a href="#features" @click="mobileMenuOpen = false" class="py-2.5 px-3 rounded-xl hover:bg-slate-50 transition-colors">Tính năng</a>
                <a href="#workflow" @click="mobileMenuOpen = false" class="py-2.5 px-3 rounded-xl hover:bg-slate-50 transition-colors">Quy trình</a>
                <a href="#architecture" @click="mobileMenuOpen = false" class="py-2.5 px-3 rounded-xl hover:bg-slate-50 transition-colors">Kiến trúc</a>
                <RouterLink to="/huong-dan" class="py-2.5 px-3 rounded-xl hover:bg-slate-50 transition-colors">Hướng dẫn</RouterLink>
                <RouterLink to="/support" class="py-2.5 px-3 rounded-xl hover:bg-slate-50 transition-colors">Liên hệ</RouterLink>
            </nav>
            <div class="mt-4 pt-4 border-t border-slate-100 flex flex-col space-y-2.5">
                                    <RouterLink to="/login" class="w-full text-center py-3 text-sm font-bold rounded-xl text-white bg-blue-600 shadow-md">
                        Đăng nhập hệ thống &rarr;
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
                <span class="text-slate-800 font-semibold">Giới thiệu</span>
            </nav>
            <RouterLink to="/" class="text-blue-600 font-bold hover:underline flex items-center gap-1">
                <span>&larr; Về trang chủ</span>
            </RouterLink>
        </div>
    </div>

    <main class="flex-grow">
        <!-- ==================================================
             1. HERO SECTION
             ================================================== -->
        <section class="relative pt-8 pb-12 sm:pt-16 sm:pb-20 lg:pt-20 lg:pb-24 overflow-hidden bg-gradient-to-b from-white via-blue-50/25 to-slate-50">
            <!-- Decorative Glow Accents -->
            <div class="absolute top-1/4 -left-40 w-80 h-80 bg-blue-400/10 rounded-full blur-3xl pointer-events-none"></div>
            <div class="absolute top-1/3 -right-40 w-80 h-80 bg-indigo-400/10 rounded-full blur-3xl pointer-events-none"></div>

            <div class="max-w-7xl mx-auto px-4 sm:px-6 lg:px-8">
                <div class="grid grid-cols-1 lg:grid-cols-12 gap-8 lg:gap-12 items-center">

                    <!-- Left Column: Copy & CTA -->
                    <div class="lg:col-span-6 text-center lg:text-left space-y-4 sm:space-y-6">
                        <!-- Pill Badge -->
                        <div class="inline-flex items-center gap-2 px-3.5 py-1.5 rounded-full bg-blue-50 border border-blue-200/80 shadow-xs">
                            <span class="w-2 h-2 rounded-full bg-blue-600 animate-pulse"></span>
                            <span class="text-xs font-bold text-blue-700 tracking-wide uppercase">
                                THỰC TẾ & HIỆU QUẢ
                            </span>
                        </div>

                        <!-- Single H1 Title -->
                        <h1 class="text-3xl sm:text-5xl lg:text-[52px] font-black text-slate-900 tracking-tight leading-[1.18]">
                            Không gian kết nối<br>
                            <span class="bg-gradient-to-r from-blue-600 via-blue-700 to-indigo-600 bg-clip-text text-transparent">
                                Học sinh – Giáo viên
                            </span>
                        </h1>

                        <!-- Description -->
                        <p class="text-base sm:text-lg text-slate-600 max-w-xl mx-auto lg:mx-0 leading-relaxed font-normal">
                                                            EasyConnect là nền tảng độc lập giúp giáo viên quản lý lớp học, chia sẻ tài liệu, giao bài tập và theo dõi kết quả học tập của học sinh.
                                                    </p>

                        <!-- CTA Actions -->
                        <div class="pt-2 flex flex-col sm:flex-row items-center justify-center lg:justify-start gap-3.5">
                                                            <RouterLink to="/register"
                                   class="w-full sm:w-auto inline-flex items-center justify-center px-7 py-3.5 text-base font-bold rounded-2xl text-white bg-blue-600 hover:bg-blue-700 shadow-lg shadow-blue-500/25 hover:shadow-xl hover:shadow-blue-500/35 transform hover:-translate-y-0.5 transition-all">
                                    <span>Trải nghiệm ngay</span>
                                    <svg class="w-5 h-5 ml-2" fill="none" stroke="currentColor" viewBox="0 0 24 24"><path stroke-linecap="round" stroke-linejoin="round" stroke-width="2.5" d="M14 5l7 7m0 0l-7 7m7-7H3"/></svg>
                                </RouterLink>

                            <a href="#features"
                               class="w-full sm:w-auto inline-flex items-center justify-center px-6 py-3.5 text-base font-semibold rounded-2xl text-slate-700 bg-white border border-slate-200/90 hover:bg-slate-50 hover:border-slate-300 shadow-xs transition-all">
                                <svg class="w-5 h-5 mr-2 text-blue-600" fill="none" stroke="currentColor" viewBox="0 0 24 24"><path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M14.752 11.168l-3.197-2.132A1 1 0 0010 9.87v4.263a1 1 0 001.555.832l3.197-2.132a1 1 0 000-1.664z"/><path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M21 12a9 9 0 11-18 0 9 9 0 0118 0z"/></svg>
                                <span>Xem giới thiệu</span>
                            </a>
                        </div>

                        <!-- 3 Core Guarantees -->
                        <div class="pt-3 flex flex-wrap items-center justify-center lg:justify-start gap-4 sm:gap-6 text-xs sm:text-sm font-semibold text-slate-600">
                            <div class="flex items-center gap-1.5 text-emerald-700 bg-emerald-50/80 px-3 py-1 rounded-full border border-emerald-200/60">
                                <svg class="w-4 h-4 text-emerald-600 shrink-0" fill="none" stroke="currentColor" viewBox="0 0 24 24"><path stroke-linecap="round" stroke-linejoin="round" stroke-width="3" d="M5 13l4 4L19 7"/></svg>
                                <span>Dễ sử dụng</span>
                            </div>
                            <div class="flex items-center gap-1.5 text-blue-700 bg-blue-50/80 px-3 py-1 rounded-full border border-blue-200/60">
                                <svg class="w-4 h-4 text-blue-600 shrink-0" fill="none" stroke="currentColor" viewBox="0 0 24 24"><path stroke-linecap="round" stroke-linejoin="round" stroke-width="3" d="M5 13l4 4L19 7"/></svg>
                                <span>Bảo mật an toàn</span>
                            </div>
                            <div class="flex items-center gap-1.5 text-indigo-700 bg-indigo-50/80 px-3 py-1 rounded-full border border-indigo-200/60">
                                <svg class="w-4 h-4 text-indigo-600 shrink-0" fill="none" stroke="currentColor" viewBox="0 0 24 24"><path stroke-linecap="round" stroke-linejoin="round" stroke-width="3" d="M5 13l4 4L19 7"/></svg>
                                <span>Tiết kiệm thời gian</span>
                            </div>
                        </div>
                    </div>

                    <!-- Right Column: Visual Device Mockup -->
                    <div class="lg:col-span-6 flex justify-center items-center">
                        <div class="relative w-full max-w-lg lg:max-w-none group">
                            <!-- Subtle Ambient Backlight -->
                            <div class="absolute -inset-1 bg-gradient-to-r from-blue-500/15 via-indigo-500/15 to-purple-500/15 rounded-3xl blur-xl transition-all duration-300 group-hover:blur-2xl"></div>

                            <!-- Image Frame -->
                            <figure class="relative rounded-2xl overflow-hidden border border-slate-200/80 bg-white shadow-xl shadow-slate-200/60 transition-transform duration-300 hover:scale-[1.01]">
                                <img src="/images/landing-hero-devices.webp"
                                     alt="Giao diện EasyConnect Teacher Workspace và Cổng kết nối Học sinh trên Laptop và Điện thoại"
                                     class="w-full h-auto object-cover"
                                     width="632"
                                     height="430"
                                     fetchpriority="high"
                                     loading="eager">
                            </figure>
                        </div>
                    </div>

                </div>
            </div>
        </section>

        <!-- ==================================================
             2. QUICK BENEFITS SECTION
             ================================================== -->
        <section class="py-6 sm:py-8 bg-white border-y border-slate-200/80" aria-label="Lợi ích nhanh">
            <div class="max-w-7xl mx-auto px-4 sm:px-6 lg:px-8">
                <div class="grid grid-cols-1 sm:grid-cols-2 lg:grid-cols-4 gap-4">

                    <!-- Benefit 1 -->
                    <div class="flex items-center gap-3.5 p-4 rounded-2xl bg-slate-50/70 border border-slate-200/80 hover:bg-blue-50/40 hover:border-blue-200 transition-all duration-200">
                        <div class="w-11 h-11 rounded-xl bg-blue-100/90 text-blue-600 flex items-center justify-center shrink-0">
                            <!-- Graduation cap icon -->
                            <svg class="w-6 h-6" fill="none" stroke="currentColor" viewBox="0 0 24 24"><path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M12 14l9-5-9-5-9 5 9 5z"/><path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M12 14l6.16-3.422a12.083 12.083 0 01.665 6.479A11.952 11.952 0 0012 20.055a11.952 11.952 0 00-6.824-2.998 12.078 12.078 0 01.665-6.479L12 14z"/><path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M12 14v7"/></svg>
                        </div>
                        <div>
                            <div class="font-bold text-slate-900 text-sm">Quản lý lớp học</div>
                            <div class="text-xs text-slate-500">Tổ chức lớp thuận tiện, linh hoạt</div>
                        </div>
                    </div>

                    <!-- Benefit 2 -->
                    <div class="flex items-center gap-3.5 p-4 rounded-2xl bg-slate-50/70 border border-slate-200/80 hover:bg-emerald-50/40 hover:border-emerald-200 transition-all duration-200">
                        <div class="w-11 h-11 rounded-xl bg-emerald-100/90 text-emerald-600 flex items-center justify-center shrink-0">
                            <!-- Document check icon -->
                            <svg class="w-6 h-6" fill="none" stroke="currentColor" viewBox="0 0 24 24"><path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M9 12h6m-6 4h6m2 5H7a2 2 0 01-2-2V5a2 2 0 012-2h5.586a1 1 0 01.707.293l5.414 5.414a1 1 0 01.293.707V19a2 2 0 01-2 2z"/></svg>
                        </div>
                        <div>
                            <div class="font-bold text-slate-900 text-sm">Giao bài tập – Chấm điểm</div>
                            <div class="text-xs text-slate-500">Tự động hóa, nhanh gọn và chuẩn xác</div>
                        </div>
                    </div>

                    <!-- Benefit 3 -->
                    <div class="flex items-center gap-3.5 p-4 rounded-2xl bg-slate-50/70 border border-slate-200/80 hover:bg-rose-50/40 hover:border-rose-200 transition-all duration-200">
                        <div class="w-11 h-11 rounded-xl bg-rose-100/90 text-rose-600 flex items-center justify-center shrink-0">
                            <!-- Chat bubble icon -->
                            <svg class="w-6 h-6" fill="none" stroke="currentColor" viewBox="0 0 24 24"><path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M8 12h.01M12 12h.01M16 12h.01M21 12c0 4.418-4.03 8-9 8a9.863 9.863 0 01-4.255-.949L3 20l1.395-3.72C3.512 15.042 3 13.574 3 12c0-4.418 4.03-8 9-8s9 3.582 9 8z"/></svg>
                        </div>
                        <div>
                            <div class="font-bold text-slate-900 text-sm">Kết nối giáo viên và học sinh</div>
                            <div class="text-xs text-slate-500">Giáo viên – Học sinh</div>
                        </div>
                    </div>

                    <!-- Benefit 4 -->
                    <div class="flex items-center gap-3.5 p-4 rounded-2xl bg-slate-50/70 border border-slate-200/80 hover:bg-teal-50/40 hover:border-teal-200 transition-all duration-200">
                        <div class="w-11 h-11 rounded-xl bg-teal-100/90 text-teal-600 flex items-center justify-center shrink-0">
                            <!-- Shield check icon -->
                            <svg class="w-6 h-6" fill="none" stroke="currentColor" viewBox="0 0 24 24"><path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M9 12l2 2 4-4m5.618-4.016A11.955 11.955 0 0112 2.944a11.955 11.955 0 01-8.618 3.04A12.02 12.02 0 003 9c0 5.591 3.824 10.29 9 11.622 5.176-1.332 9-6.03 9-11.622 0-1.042-.133-2.052-.382-3.016z"/></svg>
                        </div>
                        <div>
                            <div class="font-bold text-slate-900 text-sm">Bảo mật dữ liệu</div>
                            <div class="text-xs text-slate-500">Phiên bảo mật, phân quyền nghiêm ngặt</div>
                        </div>
                    </div>

                </div>
            </div>
        </section>

        <!-- ==================================================
             3. SECTION: CÁC TÍNH NĂNG NỔI BẬT (FEATURE GRID 4x2)
             ================================================== -->
        <section id="features" class="py-14 sm:py-20 lg:py-24 bg-slate-50/60 scroll-mt-20">
            <div class="max-w-7xl mx-auto px-4 sm:px-6 lg:px-8">

                <!-- Section Header -->
                <div class="text-center max-w-3xl mx-auto space-y-3 sm:space-y-4 mb-12 sm:mb-16">
                    <div class="inline-flex items-center gap-2 px-3.5 py-1 rounded-full bg-blue-50 border border-blue-200/80">
                        <span class="text-xs font-bold text-blue-700 tracking-wider uppercase">CÁC TÍNH NĂNG NỔI BẬT</span>
                    </div>
                    <h2 class="text-2xl sm:text-4xl lg:text-4xl font-black text-slate-900 tracking-tight">
                        Hỗ trợ toàn diện cho hoạt động dạy và học
                    </h2>
                    <p class="text-sm sm:text-base text-slate-600 leading-relaxed font-normal">
                        EasyConnect mang đến bộ công cụ đầy đủ, giúp giáo viên quản lý lớp học, giao bài tập, chia sẻ tài liệu và tương tác hiệu quả với học sinh.
                    </p>
                </div>

                <!-- 8-Feature Grid (4 cols on desktop, 2 cols on tablet, 1 col on mobile) -->
                <div class="grid grid-cols-1 md:grid-cols-2 lg:grid-cols-4 gap-6">

                    <!-- FEATURE 01: Quản lý lớp học -->
                    <div class="bg-white rounded-2xl sm:rounded-3xl p-6 border border-slate-200/90 shadow-xs hover:shadow-md transition-all duration-200 flex flex-col justify-between group">
                        <div class="space-y-3">
                            <div class="w-12 h-12 rounded-2xl bg-blue-50 text-blue-600 flex items-center justify-center group-hover:scale-105 transition-transform">
                                <svg class="w-6 h-6" fill="none" stroke="currentColor" viewBox="0 0 24 24"><path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M17 20h5v-2a3 3 0 00-5.356-1.857M17 20H7m10 0v-2c0-.656-.126-1.283-.356-1.857M7 20H2v-2a3 3 0 015.356-1.857M7 20v-2c0-.656.126-1.283.356-1.857m0 0a5.002 5.002 0 019.288 0M15 7a3 3 0 11-6 0 3 3 0 016 0zm6 3a2 2 0 11-4 0 2 2 0 014 0zM7 10a2 2 0 11-4 0 2 2 0 014 0z"/></svg>
                            </div>
                            <h3 class="text-lg font-bold text-slate-900">Quản lý lớp học</h3>
                            <p class="text-xs sm:text-sm text-slate-600 leading-relaxed">
                                Tạo và quản lý nhiều lớp học, tổ chức học sinh và theo dõi hoạt động lớp thuận tiện.
                            </p>
                        </div>

                        <!-- Mini UI: Danh sách lớp học -->
                        <div class="mt-5 pt-4 border-t border-slate-100">
                            <div class="p-3 bg-slate-50/80 rounded-xl border border-slate-200/70 space-y-2">
                                <div class="flex items-center justify-between text-xs font-bold text-slate-700">
                                    <span>Danh sách lớp học</span>
                                    <span class="w-5 h-5 rounded-full bg-blue-600 text-white flex items-center justify-center text-[10px] shadow-xs">+</span>
                                </div>
                                <div class="space-y-1.5 pt-1">
                                    <div class="flex items-center justify-between p-2 rounded-lg bg-white border border-slate-100 shadow-xs">
                                        <div class="flex items-center gap-2">
                                            <div class="w-6 h-6 rounded-md bg-blue-50 text-blue-600 flex items-center justify-center text-[10px] font-bold">8A</div>
                                            <span class="text-xs font-semibold text-slate-800">Lớp 8A</span>
                                        </div>
                                        <span class="text-[11px] font-medium text-slate-500">32 học sinh</span>
                                    </div>
                                    <div class="flex items-center justify-between p-2 rounded-lg bg-white border border-slate-100 shadow-xs">
                                        <div class="flex items-center gap-2">
                                            <div class="w-6 h-6 rounded-md bg-indigo-50 text-indigo-600 flex items-center justify-center text-[10px] font-bold">8B</div>
                                            <span class="text-xs font-semibold text-slate-800">Lớp 8B</span>
                                        </div>
                                        <span class="text-[11px] font-medium text-slate-500">28 học sinh</span>
                                    </div>
                                    <div class="flex items-center justify-between p-2 rounded-lg bg-white border border-slate-100 shadow-xs">
                                        <div class="flex items-center gap-2">
                                            <div class="w-6 h-6 rounded-md bg-sky-50 text-sky-600 flex items-center justify-center text-[10px] font-bold">9A</div>
                                            <span class="text-xs font-semibold text-slate-800">Lớp 9A</span>
                                        </div>
                                        <span class="text-[11px] font-medium text-slate-500">30 học sinh</span>
                                    </div>
                                </div>
                            </div>
                        </div>
                    </div>

                    <!-- FEATURE 02: Giao bài tập – Kiểm tra -->
                    <div class="bg-white rounded-2xl sm:rounded-3xl p-6 border border-slate-200/90 shadow-xs hover:shadow-md transition-all duration-200 flex flex-col justify-between group">
                        <div class="space-y-3">
                            <div class="w-12 h-12 rounded-2xl bg-emerald-50 text-emerald-600 flex items-center justify-center group-hover:scale-105 transition-transform">
                                <svg class="w-6 h-6" fill="none" stroke="currentColor" viewBox="0 0 24 24"><path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M9 5H7a2 2 0 00-2 2v12a2 2 0 002 2h10a2 2 0 002-2V7a2 2 0 00-2-2h-2M9 5a2 2 0 002 2h2a2 2 0 002-2M9 5a2 2 0 012-2h2a2 2 0 012 2m-6 9l2 2 4-4"/></svg>
                            </div>
                            <h3 class="text-lg font-bold text-slate-900">Giao bài tập – Kiểm tra</h3>
                            <p class="text-xs sm:text-sm text-slate-600 leading-relaxed">
                                Tạo, giao và theo dõi bài tập theo từng lớp, hỗ trợ giáo viên quản lý tiến độ học tập thuận tiện.
                            </p>
                        </div>

                        <!-- Mini UI: Minh họa bài tập -->
                        <div class="mt-5 pt-4 border-t border-slate-100">
                            <div class="p-3 bg-slate-50/80 rounded-xl border border-slate-200/70 space-y-2.5">
                                <div class="p-2.5 bg-white rounded-lg border border-slate-100 shadow-xs space-y-1">
                                    <div class="flex items-center justify-between">
                                        <span class="text-xs font-bold text-slate-800">Unit 5 - Reading</span>
                                        <span class="text-[10px] font-semibold text-emerald-700 bg-emerald-50 px-2 py-0.5 rounded-full">Đang mở</span>
                                    </div>
                                    <div class="text-[11px] text-slate-500">Lớp 8A &bull; Hạn nộp 25/09</div>
                                </div>
                                <div class="space-y-1.5 text-[11px]">
                                    <div class="flex justify-between text-slate-600">
                                        <span>Đã nộp:</span>
                                        <span class="font-bold text-emerald-600">25/28</span>
                                    </div>
                                    <div class="w-full bg-slate-200 rounded-full h-1.5 overflow-hidden">
                                        <div class="bg-emerald-500 h-1.5 rounded-full" style="width: 89%"></div>
                                    </div>
                                    <div class="flex justify-between text-slate-500">
                                        <span>Chưa nộp:</span>
                                        <span class="font-semibold text-rose-500">3/28</span>
                                    </div>
                                </div>
                                <button type="button" class="w-full py-1.5 text-center text-xs font-bold text-white bg-blue-600 rounded-lg shadow-xs hover:bg-blue-700 transition-colors">
                                    Xem chi tiết
                                </button>
                            </div>
                        </div>
                    </div>

                    <!-- FEATURE 03: Kho tài liệu học tập -->
                    <div class="bg-white rounded-2xl sm:rounded-3xl p-6 border border-slate-200/90 shadow-xs hover:shadow-md transition-all duration-200 flex flex-col justify-between group">
                        <div class="space-y-3">
                            <div class="w-12 h-12 rounded-2xl bg-rose-50 text-rose-600 flex items-center justify-center group-hover:scale-105 transition-transform">
                                <svg class="w-6 h-6" fill="none" stroke="currentColor" viewBox="0 0 24 24"><path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M5 19a2 2 0 01-2-2V7a2 2 0 012-2h4l2 2h4a2 2 0 012 2v1M5 19h14a2 2 0 002-2v-5a2 2 0 00-2-2H9a2 2 0 00-2 2v5a2 2 0 01-2 2z"/></svg>
                            </div>
                            <h3 class="text-lg font-bold text-slate-900">Kho tài liệu học tập</h3>
                            <p class="text-xs sm:text-sm text-slate-600 leading-relaxed">
                                Lưu trữ, tổ chức và chia sẻ tài liệu, giáo án, bài giảng và học liệu cho học sinh.
                            </p>
                        </div>

                        <!-- Mini UI: Danh sách file -->
                        <div class="mt-5 pt-4 border-t border-slate-100">
                            <div class="p-3 bg-slate-50/80 rounded-xl border border-slate-200/70 space-y-2">
                                <div class="text-xs font-bold text-slate-700">Tài liệu mới</div>
                                <div class="space-y-1.5">
                                    <div class="flex items-center gap-2 p-1.5 rounded-lg bg-white border border-slate-100 shadow-xs">
                                        <span class="w-6 h-6 rounded bg-rose-50 text-rose-600 text-[9px] font-black flex items-center justify-center shrink-0">PDF</span>
                                        <span class="text-xs font-medium text-slate-700 truncate">Vocabulary Unit 5.pdf</span>
                                    </div>
                                    <div class="flex items-center gap-2 p-1.5 rounded-lg bg-white border border-slate-100 shadow-xs">
                                        <span class="w-6 h-6 rounded bg-amber-50 text-amber-600 text-[9px] font-black flex items-center justify-center shrink-0">PPT</span>
                                        <span class="text-xs font-medium text-slate-700 truncate">Grammar Review.pptx</span>
                                    </div>
                                    <div class="flex items-center gap-2 p-1.5 rounded-lg bg-white border border-slate-100 shadow-xs">
                                        <span class="w-6 h-6 rounded bg-emerald-50 text-emerald-600 text-[9px] font-black flex items-center justify-center shrink-0">MP4</span>
                                        <span class="text-xs font-medium text-slate-700 truncate">Video Speaking.mp4</span>
                                    </div>
                                </div>
                            </div>
                        </div>
                    </div>

                    <!-- FEATURE 04: Tin nhắn – Thông báo -->
                    <div class="bg-white rounded-2xl sm:rounded-3xl p-6 border border-slate-200/90 shadow-xs hover:shadow-md transition-all duration-200 flex flex-col justify-between group">
                        <div class="space-y-3">
                            <div class="w-12 h-12 rounded-2xl bg-purple-50 text-purple-600 flex items-center justify-center group-hover:scale-105 transition-transform">
                                <svg class="w-6 h-6" fill="none" stroke="currentColor" viewBox="0 0 24 24"><path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M8 10h.01M12 10h.01M16 10h.01M9 16H5a2 2 0 01-2-2V6a2 2 0 012-2h14a2 2 0 012 2v8a2 2 0 01-2 2h-5l-5 5v-5z"/></svg>
                            </div>
                            <h3 class="text-lg font-bold text-slate-900">Tin nhắn – Thông báo</h3>
                            <p class="text-xs sm:text-sm text-slate-600 leading-relaxed">
                                Gửi thông báo, nhắc nhở và trao đổi trực tiếp với học sinh ngay trong hệ thống.
                            </p>
                        </div>

                        <!-- Mini UI: Hội thoại -->
                        <div class="mt-5 pt-4 border-t border-slate-100">
                            <div class="p-3 bg-slate-50/80 rounded-xl border border-slate-200/70 space-y-2">
                                <div class="p-2 rounded-lg bg-blue-50/90 border border-blue-100 text-[11px] space-y-1">
                                    <div class="flex items-center justify-between font-bold text-blue-900 text-[10px]">
                                        <span>Giáo viên</span>
                                        <span class="text-slate-400 font-normal">15:30</span>
                                    </div>
                                    <p class="text-slate-700 leading-snug">Các em nhớ nộp bài Unit 5 trước ngày 25/09 nhé!</p>
                                </div>
                                <div class="p-2 rounded-lg bg-white border border-slate-200/80 text-[11px] space-y-1 ml-3">
                                    <div class="flex items-center justify-between font-bold text-slate-900 text-[10px]">
                                        <span>Học sinh</span>
                                        <span class="text-slate-400 font-normal">15:32</span>
                                    </div>
                                    <p class="text-slate-700 leading-snug">Vâng ạ, cảm ơn thầy/cô!</p>
                                </div>
                            </div>
                        </div>
                    </div>

                    <!-- FEATURE 05: Lịch học – Hoạt động -->
                    <div class="bg-white rounded-2xl sm:rounded-3xl p-6 border border-slate-200/90 shadow-xs hover:shadow-md transition-all duration-200 flex flex-col justify-between group">
                        <div class="space-y-3">
                            <div class="w-12 h-12 rounded-2xl bg-amber-50 text-amber-600 flex items-center justify-center group-hover:scale-105 transition-transform">
                                <svg class="w-6 h-6" fill="none" stroke="currentColor" viewBox="0 0 24 24"><path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M8 7V3m8 4V3m-9 8h10M5 21h14a2 2 0 002-2V7a2 2 0 00-2-2H5a2 2 0 00-2 2v12a2 2 0 002 2z"/></svg>
                            </div>
                            <h3 class="text-lg font-bold text-slate-900">Lịch học – Hoạt động</h3>
                            <p class="text-xs sm:text-sm text-slate-600 leading-relaxed">
                                Theo dõi thời khóa biểu, lịch học, lịch kiểm tra và các hoạt động của lớp.
                            </p>
                        </div>

                        <!-- Mini UI: Mini Calendar Tháng 9, 2026 -->
                        <div class="mt-5 pt-4 border-t border-slate-100">
                            <div class="p-3 bg-slate-50/80 rounded-xl border border-slate-200/70 space-y-2">
                                <div class="flex items-center justify-between text-xs font-bold text-slate-800">
                                    <span>Tháng 9, 2026</span>
                                    <span class="text-[10px] text-blue-600 font-semibold">&rarr;</span>
                                </div>
                                <div class="grid grid-cols-7 gap-1 text-center text-[10px] font-semibold text-slate-400">
                                    <span>T2</span><span>T3</span><span>T4</span><span>T5</span><span>T6</span><span>T7</span><span>CN</span>
                                </div>
                                <div class="grid grid-cols-7 gap-1 text-center text-[11px] font-medium text-slate-700">
                                    <span class="text-slate-300">31</span><span>1</span><span>2</span><span>3</span><span>4</span><span>5</span><span>6</span>
                                    <span>7</span><span>8</span><span>9</span><span>10</span><span>11</span><span>12</span><span>13</span>
                                    <span>14</span><span>15</span><span>16</span><span>17</span><span>18</span><span>19</span><span>20</span>
                                    <span>21</span><span>22</span><span>23</span><span>24</span>
                                    <span class="w-6 h-6 rounded-full bg-blue-600 text-white font-bold flex items-center justify-center mx-auto shadow-xs">25</span>
                                    <span>26</span><span>27</span>
                                </div>
                            </div>
                        </div>
                    </div>

                    <!-- FEATURE 06: Theo dõi kết quả học tập -->
                    <div class="bg-white rounded-2xl sm:rounded-3xl p-6 border border-slate-200/90 shadow-xs hover:shadow-md transition-all duration-200 flex flex-col justify-between group">
                        <div class="space-y-3">
                            <div class="w-12 h-12 rounded-2xl bg-sky-50 text-sky-600 flex items-center justify-center group-hover:scale-105 transition-transform">
                                <svg class="w-6 h-6" fill="none" stroke="currentColor" viewBox="0 0 24 24"><path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M9 19v-6a2 2 0 00-2-2H5a2 2 0 00-2 2v6a2 2 0 002 2h2a2 2 0 002-2zm0 0V9a2 2 0 012-2h2a2 2 0 012 2v10m-6 0a2 2 0 002 2h2a2 2 0 002-2m0 0V5a2 2 0 012-2h2a2 2 0 012 2v14a2 2 0 01-2 2h-2a2 2 0 01-2-2z"/></svg>
                            </div>
                            <h3 class="text-lg font-bold text-slate-900">Theo dõi kết quả học tập</h3>
                            <p class="text-xs sm:text-sm text-slate-600 leading-relaxed">
                                Giúp giáo viên và học sinh dễ dàng theo dõi quá trình học tập và các hoạt động liên quan.
                            </p>
                        </div>

                        <!-- Mini UI: Tiến độ nộp bài & donut ring -->
                        <div class="mt-5 pt-4 border-t border-slate-100">
                            <div class="p-3 bg-slate-50/80 rounded-xl border border-slate-200/70 space-y-2">
                                <div class="text-xs font-bold text-slate-800">Tiến độ nộp bài</div>
                                <div class="text-[10px] text-slate-500">Lớp 8A – Unit 5</div>
                                <div class="flex items-center gap-3 pt-1">
                                    <div class="relative w-12 h-12 flex items-center justify-center shrink-0">
                                        <svg class="w-12 h-12 -rotate-90" viewBox="0 0 36 36">
                                            <circle cx="18" cy="18" r="14" fill="none" stroke="#E2E8F0" stroke-width="4"></circle>
                                            <circle cx="18" cy="18" r="14" fill="none" stroke="#0D9488" stroke-width="4" stroke-dasharray="88" stroke-dashoffset="9" stroke-linecap="round"></circle>
                                        </svg>
                                        <span class="absolute text-[11px] font-black text-slate-800">90%</span>
                                    </div>
                                    <div class="text-[10.5px] space-y-0.5 text-slate-600">
                                        <div class="flex items-center gap-1.5"><span class="w-1.5 h-1.5 rounded-full bg-teal-600"></span>Đã nộp: 25</div>
                                        <div class="flex items-center gap-1.5"><span class="w-1.5 h-1.5 rounded-full bg-rose-500"></span>Chưa nộp: 3</div>
                                        <div class="flex items-center gap-1.5"><span class="w-1.5 h-1.5 rounded-full bg-slate-400"></span>Tổng: 28</div>
                                    </div>
                                </div>
                            </div>
                        </div>
                    </div>

                    <!-- FEATURE 07: Sử dụng trên mọi thiết bị -->
                    <div class="bg-white rounded-2xl sm:rounded-3xl p-6 border border-slate-200/90 shadow-xs hover:shadow-md transition-all duration-200 flex flex-col justify-between group">
                        <div class="space-y-3">
                            <div class="w-12 h-12 rounded-2xl bg-teal-50 text-teal-600 flex items-center justify-center group-hover:scale-105 transition-transform">
                                <svg class="w-6 h-6" fill="none" stroke="currentColor" viewBox="0 0 24 24"><path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M12 18h.01M7 21h10a2 2 0 002-2V5a2 2 0 00-2-2H7a2 2 0 00-2 2v14a2 2 0 002 2z"/></svg>
                            </div>
                            <h3 class="text-lg font-bold text-slate-900">Sử dụng trên mọi thiết bị</h3>
                            <p class="text-xs sm:text-sm text-slate-600 leading-relaxed">
                                Truy cập EasyConnect trên máy tính, điện thoại và máy tính bảng với giao diện responsive tối ưu.
                            </p>
                        </div>

                        <!-- Mini UI: Visual device mockup -->
                        <div class="mt-5 pt-4 border-t border-slate-100 flex items-center justify-center">
                            <div class="w-full rounded-xl overflow-hidden border border-slate-200/80 bg-slate-50 shadow-xs flex items-center justify-center p-2">
                                <img src="/images/landing-multidevice.webp"
                                     alt="Giao diện EasyConnect trên laptop, tablet và điện thoại di động"
                                     class="max-h-24 w-auto object-contain"
                                     width="230"
                                     height="118"
                                     loading="lazy">
                            </div>
                        </div>
                    </div>

                    <!-- FEATURE 08: An toàn & Bảo mật -->
                    <div class="bg-white rounded-2xl sm:rounded-3xl p-6 border border-slate-200/90 shadow-xs hover:shadow-md transition-all duration-200 flex flex-col justify-between group">
                        <div class="space-y-3">
                            <div class="w-12 h-12 rounded-2xl bg-rose-50 text-rose-600 flex items-center justify-center group-hover:scale-105 transition-transform">
                                <svg class="w-6 h-6" fill="none" stroke="currentColor" viewBox="0 0 24 24"><path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M20.618 5.984A11.955 11.955 0 0112 2.944a11.955 11.955 0 01-8.618 3.04A12.02 12.02 0 003 9c0 5.591 3.824 10.29 9 11.622 5.176-1.332 9-6.03 9-11.622 0-1.042-.133-2.052-.382-3.016zM12 9v4m0 4h.01"/></svg>
                            </div>
                            <h3 class="text-lg font-bold text-slate-900">An toàn – Bảo mật</h3>
                            <p class="text-xs sm:text-sm text-slate-600 leading-relaxed">
                                Dữ liệu được kiểm soát theo phiên đăng nhập và phạm vi người dùng, giúp bảo vệ thông tin học tập.
                            </p>
                        </div>

                        <!-- Mini UI: 3D Shield & Security Badges -->
                        <div class="mt-5 pt-4 border-t border-slate-100">
                            <div class="p-3 bg-slate-50/80 rounded-xl border border-slate-200/70 space-y-2">
                                <div class="flex items-center justify-center py-1">
                                    <div class="w-11 h-11 rounded-2xl bg-gradient-to-tr from-blue-600 to-indigo-500 text-white flex items-center justify-center shadow-md shadow-blue-500/25">
                                        <svg class="w-6 h-6" fill="none" stroke="currentColor" viewBox="0 0 24 24"><path stroke-linecap="round" stroke-linejoin="round" stroke-width="2.5" d="M9 12l2 2 4-4m5.618-4.016A11.955 11.955 0 0112 2.944a11.955 11.955 0 01-8.618 3.04A12.02 12.02 0 003 9c0 5.591 3.824 10.29 9 11.622 5.176-1.332 9-6.03 9-11.622 0-1.042-.133-2.052-.382-3.016z"/></svg>
                                    </div>
                                </div>
                                <div class="grid grid-cols-2 gap-1 text-[10px] font-semibold text-slate-600 text-center">
                                    <span class="p-1 rounded bg-white border border-slate-200/80 truncate">Signed ULID</span>
                                    <span class="p-1 rounded bg-white border border-slate-200/80 truncate">HttpOnly Cookie</span>
                                    <span class="p-1 rounded bg-white border border-slate-200/80 truncate">Server Timer</span>
                                    <span class="p-1 rounded bg-white border border-slate-200/80 truncate">Chống IDOR</span>
                                </div>
                            </div>
                        </div>
                    </div>

                </div>

            </div>
        </section>

        <!-- ==================================================
             4. SECTION: EASYCONNECT HOẠT ĐỘNG NHƯ THẾ NÀO? (4 BƯỚC)
             ================================================== -->
        <section id="workflow" class="py-14 sm:py-20 lg:py-24 bg-white border-y border-slate-200/80 scroll-mt-20">
            <div class="max-w-7xl mx-auto px-4 sm:px-6 lg:px-8">

                <!-- Section Header -->
                <div class="text-center max-w-3xl mx-auto space-y-3 sm:space-y-4 mb-12 sm:mb-16">
                    <div class="inline-flex items-center gap-2 px-3.5 py-1 rounded-full bg-blue-50 border border-blue-200/80">
                        <span class="text-xs font-bold text-blue-700 tracking-wider uppercase">QUY TRÌNH HOẠT ĐỘNG ĐƠN GIẢN</span>
                    </div>
                    <h2 class="text-2xl sm:text-4xl lg:text-4xl font-black text-slate-900 tracking-tight">
                        Bắt đầu sử dụng EasyConnect chỉ với 4 bước
                    </h2>
                    <p class="text-sm sm:text-base text-slate-600 leading-relaxed font-normal">
                        Dễ dàng triển khai và sử dụng ngay trong vài phút
                    </p>
                </div>

                <!-- 4 Steps Flow (Horizontal Stepper on Desktop, Vertical Timeline on Mobile) -->
                <div class="relative">

                    <!-- Desktop Connecting Arrow Line -->
                    <div class="hidden lg:block absolute top-1/2 left-0 right-0 h-0.5 -translate-y-8 z-0">
                        <div class="w-full h-full border-t-2 border-dashed border-slate-200"></div>
                    </div>

                    <div class="grid grid-cols-1 md:grid-cols-2 lg:grid-cols-4 gap-6 lg:gap-8 relative z-10">

                        <!-- Step 1 -->
                        <div class="p-6 rounded-2xl sm:rounded-3xl bg-slate-50 border border-slate-200/80 shadow-xs hover:border-blue-300 hover:shadow-md transition-all text-center space-y-4">
                            <div class="w-14 h-14 rounded-2xl bg-blue-600 text-white font-black text-xl flex items-center justify-center mx-auto shadow-md shadow-blue-500/25">
                                1
                            </div>
                            <div class="space-y-1.5">
                                <h3 class="text-base sm:text-lg font-bold text-slate-900">Tạo / tham gia lớp học</h3>
                                <p class="text-xs sm:text-sm text-slate-600 leading-relaxed">
                                                                            Thiết lập lớp và mời học sinh bằng mã lớp hoặc liên kết lời mời.
                                                                    </p>
                            </div>
                        </div>

                        <!-- Step 2 -->
                        <div class="p-6 rounded-2xl sm:rounded-3xl bg-slate-50 border border-slate-200/80 shadow-xs hover:border-teal-300 hover:shadow-md transition-all text-center space-y-4">
                            <div class="w-14 h-14 rounded-2xl bg-teal-600 text-white font-black text-xl flex items-center justify-center mx-auto shadow-md shadow-teal-500/25">
                                2
                            </div>
                            <div class="space-y-1.5">
                                <h3 class="text-base sm:text-lg font-bold text-slate-900">Giao bài tập & chia sẻ</h3>
                                <p class="text-xs sm:text-sm text-slate-600 leading-relaxed">
                                    Soạn và giao bài tập, chia sẻ giáo án, học liệu trực tiếp cho từng lớp.
                                </p>
                            </div>
                        </div>

                        <!-- Step 3 -->
                        <div class="p-6 rounded-2xl sm:rounded-3xl bg-slate-50 border border-slate-200/80 shadow-xs hover:border-amber-300 hover:shadow-md transition-all text-center space-y-4">
                            <div class="w-14 h-14 rounded-2xl bg-amber-500 text-white font-black text-xl flex items-center justify-center mx-auto shadow-md shadow-amber-500/25">
                                3
                            </div>
                            <div class="space-y-1.5">
                                <h3 class="text-base sm:text-lg font-bold text-slate-900">Học sinh thực hiện</h3>
                                <p class="text-xs sm:text-sm text-slate-600 leading-relaxed">
                                    Học sinh làm bài, nộp bài trực tuyến và tương tác dễ dàng trên mọi thiết bị.
                                </p>
                            </div>
                        </div>

                        <!-- Step 4 -->
                        <div class="p-6 rounded-2xl sm:rounded-3xl bg-slate-50 border border-slate-200/80 shadow-xs hover:border-purple-300 hover:shadow-md transition-all text-center space-y-4">
                            <div class="w-14 h-14 rounded-2xl bg-purple-600 text-white font-black text-xl flex items-center justify-center mx-auto shadow-md shadow-purple-500/25">
                                4
                            </div>
                            <div class="space-y-1.5">
                                <h3 class="text-base sm:text-lg font-bold text-slate-900">Theo dõi kết quả</h3>
                                <p class="text-xs sm:text-sm text-slate-600 leading-relaxed">
                                    Giáo viên – Học sinh xem báo cáo, chấm điểm và nhận xét tiến độ.
                                </p>
                            </div>
                        </div>

                    </div>

                </div>

            </div>
        </section>

        <!-- ==================================================
             5. SECTION: KIẾN TRÚC VẬN HÀNH EASYCONNECT
             ================================================== -->
        <section id="architecture" class="py-14 sm:py-20 lg:py-24 bg-gradient-to-b from-slate-50 via-blue-50/20 to-white scroll-mt-20">
            <div class="max-w-6xl mx-auto px-4 sm:px-6 lg:px-8">

                <!-- Section Header -->
                <div class="text-center max-w-3xl mx-auto space-y-3 sm:space-y-4 mb-12 sm:mb-16">
                    <div class="inline-flex items-center gap-2 px-3.5 py-1 rounded-full bg-blue-50 border border-blue-200/80">
                        <span class="text-xs font-bold text-blue-700 tracking-wider uppercase">KIẾN TRÚC VẬN HÀNH ĐỘC LẬP</span>
                    </div>
                    <h2 class="text-2xl sm:text-4xl lg:text-4xl font-black text-slate-900 tracking-tight">
                        Mô hình vận hành của EasyConnect
                    </h2>
                    <p class="text-sm sm:text-base text-slate-600 leading-relaxed font-normal">
                        EasyConnect tích hợp toàn bộ quy trình giảng dạy, quản lý học liệu và khảo thí trực tuyến vào một nền tảng thống nhất cho giáo viên và học sinh.
                    </p>
                </div>

                <!-- Interactive Architecture Diagram -->
                <div class="bg-white rounded-3xl p-6 sm:p-10 border border-slate-200/90 shadow-sm space-y-8">

                    <!-- Top Tier: EasyConnect Core Platform -->
                    <div class="max-w-md mx-auto text-center p-5 rounded-2xl bg-gradient-to-r from-blue-700 to-indigo-700 text-white shadow-lg space-y-1.5">
                        <div class="text-xs font-bold text-blue-200 uppercase tracking-widest">NỀN TẢNG CỐT LÕI</div>
                        <div class="text-xl sm:text-2xl font-black tracking-tight">EasyConnect Platform</div>
                        <p class="text-xs text-blue-100">Quản lý học tập, tổ chức lớp học, lưu trữ học liệu và khảo thí trực tuyến độc lập</p>
                    </div>

                    <!-- Connection Flow Down -->
                    <div class="flex flex-col items-center justify-center space-y-1">
                        <div class="w-0.5 h-6 bg-blue-400"></div>
                        <div class="px-3 py-1 rounded-full bg-blue-50 border border-blue-200 text-[11px] font-bold text-blue-700">
                            Các phân hệ chức năng chuyên biệt &darr;
                        </div>
                        <div class="w-0.5 h-6 bg-blue-400"></div>
                    </div>

                    <!-- Middle Tier: Modules -->
                    <div class="max-w-xl mx-auto text-center p-6 rounded-2xl bg-slate-900 text-white shadow-xl space-y-2">
                        <div class="text-xs font-bold text-blue-400 uppercase tracking-widest">CHU TRÌNH HỌC TẬP &amp; KHẢO THÍ</div>
                        <div class="text-lg sm:text-xl font-bold tracking-tight">Lớp học · Kho tài liệu · Bài tập · Ngân hàng câu hỏi · Khảo thí</div>
                        <p class="text-xs text-slate-300 max-w-md mx-auto">
                            Tích hợp Google Drive, kiểm tra trực tuyến bảo mật với Authoritative Server Timer và Snapshot đề thi bất biến.
                        </p>
                    </div>

                    <!-- Branching Connectors -->
                    <div class="hidden sm:flex items-center justify-center">
                        <svg class="w-full max-w-xl h-10 text-blue-400" viewBox="0 0 600 40" fill="none">
                            <path d="M300 0 V15 M300 15 H150 V40 M300 15 H450 V40" stroke="currentColor" stroke-width="2" stroke-dasharray="4 4"/>
                        </svg>
                    </div>

                    <!-- 3 Entities: Giáo viên, Học sinh, Phụ huynh -->
                    <div class="grid grid-cols-1 sm:grid-cols-2 gap-4 pt-2">

                        <!-- Node 1: Giáo viên -->
                        <div class="p-5 rounded-2xl bg-blue-50/60 border border-blue-200/80 text-center space-y-2">
                            <div class="w-10 h-10 rounded-xl bg-blue-600 text-white flex items-center justify-center mx-auto shadow-sm">
                                <svg class="w-5 h-5" fill="none" stroke="currentColor" viewBox="0 0 24 24"><path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M16 7a4 4 0 11-8 0 4 4 0 018 0zM12 14a7 7 0 00-7 7h14a7 7 0 00-7-7z"/></svg>
                            </div>
                            <h3 class="text-base font-bold text-slate-900">Giáo viên</h3>
                            <p class="text-xs text-slate-600 leading-relaxed">
                                Quản lý lớp học, chia sẻ bài giảng, giao bài tập, tạo đề thi từ Word/Excel, chấm bài và theo dõi tiến độ.
                            </p>
                        </div>

                        <!-- Node 2: Học sinh -->
                        <div class="p-5 rounded-2xl bg-indigo-50/60 border border-indigo-200/80 text-center space-y-2">
                            <div class="w-10 h-10 rounded-xl bg-indigo-600 text-white flex items-center justify-center mx-auto shadow-sm">
                                <svg class="w-5 h-5" fill="none" stroke="currentColor" viewBox="0 0 24 24"><path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M12 14l9-5-9-5-9 5 9 5z"/><path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M12 14l6.16-3.422a12.083 12.083 0 01.665 6.479A11.952 11.952 0 0012 20.055a11.952 11.952 0 00-6.824-2.998 12.078 12.078 0 01.665-6.479L12 14z"/></svg>
                            </div>
                            <h3 class="text-base font-bold text-slate-900">Học sinh</h3>
                            <p class="text-xs text-slate-600 leading-relaxed">
                                Tham gia lớp học bằng Mã lớp 6 ký tự, xem học liệu, nộp bài tập và làm bài kiểm tra trắc nghiệm trực tuyến.
                            </p>
                        </div>

                        <!-- Node 3: Phụ huynh -->

                    </div>

                </div>

            </div>
        </section>

        <!-- ==================================================
             6. FINAL CTA SECTION (CÙNG EASYCONNECT...)
             ================================================== -->
        <section class="py-12 sm:py-16 bg-white">
            <div class="max-w-7xl mx-auto px-4 sm:px-6 lg:px-8">
                <div class="rounded-3xl bg-gradient-to-r from-blue-50/90 via-indigo-50/50 to-slate-50 border border-slate-200/90 p-8 sm:p-12 lg:p-14 overflow-hidden relative shadow-sm">

                    <div class="grid grid-cols-1 lg:grid-cols-12 gap-8 items-center">

                        <!-- Left: Illustration -->
                        <div class="lg:col-span-5 flex justify-center lg:justify-start">
                            <img src="/images/landing-family-cta.webp"
                                 alt="Giáo viên và Học sinh cùng đồng hành với EasyConnect"
                                 class="w-full max-w-sm h-auto object-contain rounded-2xl"
                                 width="490"
                                 height="232"
                                 loading="lazy">
                        </div>

                        <!-- Right: Headline & CTA Buttons -->
                        <div class="lg:col-span-7 text-center lg:text-left space-y-4">
                            <h2 class="text-2xl sm:text-3xl lg:text-4xl font-black text-slate-900 tracking-tight leading-snug">
                                Cùng EasyConnect xây dựng môi trường học tập<br>
                                <span class="bg-gradient-to-r from-blue-600 via-indigo-600 to-blue-700 bg-clip-text text-transparent">
                                    kết nối – chủ động – hiệu quả
                                </span>
                            </h2>
                            <p class="text-sm sm:text-base text-slate-600 max-w-xl mx-auto lg:mx-0 leading-relaxed">
                                Giúp giáo viên tiết kiệm thời gian, học sinh học tập chủ động.
                            </p>
                            <div class="pt-2 flex flex-col sm:flex-row items-center justify-center lg:justify-start gap-3.5">
                                                                    <RouterLink to="/register"
                                       class="w-full sm:w-auto inline-flex items-center justify-center px-7 py-3.5 text-base font-bold rounded-2xl text-white bg-blue-600 hover:bg-blue-700 shadow-lg shadow-blue-500/25 hover:shadow-xl hover:shadow-blue-500/35 transform hover:-translate-y-0.5 transition-all">
                                        <span>Trải nghiệm ngay</span>
                                        <svg class="w-5 h-5 ml-2" fill="none" stroke="currentColor" viewBox="0 0 24 24"><path stroke-linecap="round" stroke-linejoin="round" stroke-width="2.5" d="M14 5l7 7m0 0l-7 7m7-7H3"/></svg>
                                    </RouterLink>

                                <RouterLink to="/support"
                                   class="w-full sm:w-auto inline-flex items-center justify-center px-6 py-3.5 text-base font-semibold rounded-2xl text-slate-700 bg-white border border-slate-200/90 hover:bg-slate-50 hover:border-slate-300 shadow-xs transition-all">
                                    <svg class="w-5 h-5 mr-2 text-blue-600" fill="none" stroke="currentColor" viewBox="0 0 24 24"><path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M18.364 5.636l-3.536 3.536m0 5.656l3.536 3.536M9.172 9.172L5.636 5.636m3.536 9.192l-3.536 3.536M21 12a9 9 0 11-18 0 9 9 0 0118 0zm-5 0a4 4 0 11-8 0 4 4 0 018 0z"/></svg>
                                    <span>Liên hệ tư vấn</span>
                                </RouterLink>
                            </div>
                        </div>

                    </div>

                </div>
            </div>
        </section>

    </main>

    <!-- ==================================================
         FOOTER
         ================================================== -->
    <footer class="bg-slate-900 text-slate-300 pt-16 pb-12 border-t border-slate-800">
        <div class="max-w-7xl mx-auto px-4 sm:px-6 lg:px-8">
            <div class="grid grid-cols-1 md:grid-cols-2 lg:grid-cols-5 gap-10 pb-12 border-b border-slate-800">

                <!-- Brand col (2 cols wide on lg) -->
                <div class="lg:col-span-2 space-y-4">
                    <RouterLink to="/" class="inline-flex items-center gap-3">
                        <img src="/images/logo-ui.webp" alt="EasyConnect" class="h-9 w-auto brightness-110" width="36" height="36">
                        <div class="flex flex-col">
                            <span class="text-xl font-black text-white tracking-tight leading-none">EasyConnect</span>
                            <span class="text-[9.5px] font-bold text-blue-400 tracking-wider uppercase mt-1">KẾT NỐI GIÁO VIÊN – HỌC SINH</span>
                        </div>
                    </RouterLink>
                    <p class="text-sm text-slate-400 max-w-sm leading-relaxed">
                        Không gian làm việc dành cho Giáo viên và Không gian học tập của Học sinh. Quản lý lớp học, học liệu, bài tập và khảo thí an toàn trên một nền tảng thống nhất.
                    </p>
                    <div class="text-xs text-slate-500">
                        Nền tảng quản lý học tập và kiểm tra trực tuyến độc lập &bull; <span class="text-slate-400 font-mono">connect.easycheck.io.vn</span>
                    </div>
                </div>

                <!-- Col 1: Sản phẩm -->
                <div class="space-y-3">
                    <div class="text-sm font-bold text-white uppercase tracking-wider">Sản phẩm</div>
                    <ul class="space-y-2 text-sm text-slate-400">
                        <li><a href="#features" class="hover:text-white transition-colors">Tính năng nổi bật</a></li>
                        <li><RouterLink to="/gioi-thieu" class="hover:text-white transition-colors">Giới thiệu EasyConnect</RouterLink></li>
                        <li><RouterLink to="/huong-dan" class="hover:text-white transition-colors">Hướng dẫn sử dụng</RouterLink></li>
                        <li><RouterLink to="/bao-mat" class="hover:text-white transition-colors">Bảo mật & Quyền riêng tư</RouterLink></li>
                        <li><RouterLink to="/pricing" class="hover:text-white transition-colors">Bảng giá dịch vụ</RouterLink></li>
                    </ul>
                </div>

                <!-- Col 2: Hỗ trợ -->
                <div class="space-y-3">
                    <div class="text-sm font-bold text-white uppercase tracking-wider">Hỗ trợ & Hỏi đáp</div>
                    <ul class="space-y-2 text-sm text-slate-400">
                        <li><RouterLink to="/faq" class="hover:text-white transition-colors">Hỏi đáp thường gặp (FAQ)</RouterLink></li>
                        <li><RouterLink to="/support" class="hover:text-white transition-colors">Trung tâm hỗ trợ</RouterLink></li>
                        <li><RouterLink to="/huong-dan" class="hover:text-white transition-colors">Cẩm nang bắt đầu</RouterLink></li>
                        <li><RouterLink to="/data-deletion" class="hover:text-white transition-colors">Yêu cầu xóa dữ liệu</RouterLink></li>
                    </ul>
                </div>

                <!-- Col 3: Pháp lý -->
                <div class="space-y-3">
                    <div class="text-sm font-bold text-white uppercase tracking-wider">Pháp lý</div>
                    <ul class="space-y-2 text-sm text-slate-400">
                        <li><RouterLink to="/terms-of-service" class="hover:text-white transition-colors">Điều khoản sử dụng</RouterLink></li>
                        <li><RouterLink to="/privacy-policy" class="hover:text-white transition-colors">Chính sách bảo mật</RouterLink></li>
                        <li><RouterLink to="/data-deletion" class="hover:text-white transition-colors">Yêu cầu xóa dữ liệu</RouterLink></li>
                    </ul>
                </div>

            </div>

            <!-- Bottom Copyright Bar -->
            <div class="pt-8 flex flex-col sm:flex-row items-center justify-between text-xs text-slate-500 gap-4">
                <div>
                    &copy; 2026 EasyConnect. Toàn quyền bảo lưu.
                </div>
                <div class="flex items-center space-x-6">
                    <RouterLink to="/privacy-policy" class="hover:text-slate-400 transition-colors">Bảo mật</RouterLink>
                    <RouterLink to="/terms-of-service" class="hover:text-slate-400 transition-colors">Điều khoản</RouterLink>
                    <RouterLink to="/support" class="hover:text-slate-400 transition-colors">Hỗ trợ</RouterLink>
                </div>
            </div>
        </div>
    </footer>

    <!-- Interactive Navigation Scripts -->

  </div>
</template>

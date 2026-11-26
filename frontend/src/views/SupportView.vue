<template>
  <div class="ec-public-copy text-slate-700">
    <!-- Top Bar Navigation Breadcrumb -->
    <div class="bg-white border-b border-slate-200 py-3">
        <div class="max-w-4xl mx-auto px-4 sm:px-6 lg:px-8 flex items-center justify-between text-xs text-slate-500">
            <nav aria-label="Breadcrumb" class="flex items-center space-x-2">
                <RouterLink to="/" class="hover:text-blue-600 transition-colors">Trang chủ</RouterLink>
                <span>&rsaquo;</span>
                <span class="text-slate-800 font-semibold">Trung tâm Hỗ trợ</span>
            </nav>
            <RouterLink to="/" class="text-blue-600 font-bold hover:underline flex items-center">
                <span>&larr; Về trang chủ</span>
            </RouterLink>
        </div>
    </div>

    <main class="min-h-screen bg-slate-50 py-12">
        <div class="max-w-4xl mx-auto px-4 sm:px-6 lg:px-8">
            <article class="bg-white shadow-sm rounded-2xl border border-slate-200 p-8 sm:p-12">
                <!-- Header -->
                <header class="border-b border-slate-200 pb-6 mb-8">
                    <div class="flex items-center space-x-3 mb-4">
                        <img src="/images/logo-ui.webp" alt="EasyConnect Logo" class="h-8 w-auto" width="32" height="32">
                        <span class="text-sm font-bold text-blue-600 uppercase tracking-wider">
                                                            Hỗ trợ EasyConnect
                            </span>
                    </div>
                    <h1 class="text-3xl font-black text-slate-900 tracking-tight">Trung tâm Hỗ trợ & Chăm sóc Khách hàng</h1>
                    <p class="mt-2 text-sm text-slate-500">Chúng tôi luôn sẵn sàng hỗ trợ nhà trường, thầy cô và các em học sinh.</p>
                </header>

                <!-- Contact Channels Grid -->
                <div class="grid grid-cols-1 sm:grid-cols-2 gap-6 mb-12">
                    <!-- Zalo Support -->
                    <a href="https://zalo.me/0356130399" target="_blank" rel="noopener noreferrer"
                       class="group flex flex-col justify-between p-6 rounded-2xl border border-slate-200 bg-white hover:border-blue-400 hover:shadow-md hover:-translate-y-0.5 transition-all duration-200 text-center">
                        <div class="flex flex-col items-center">
                            <div class="w-12 h-12 rounded-xl bg-blue-50 text-[#0068FF] flex items-center justify-center mb-3 group-hover:scale-105 transition-transform shadow-sm">
                                <svg class="w-7 h-7" viewBox="0 0 48 48" fill="none" xmlns="http://www.w3.org/2000/svg">
                                    <rect width="48" height="48" rx="10" fill="#0068FF"/>
                                    <path d="M12 24C12 17.65 17.15 12.5 23.5 12.5C29.85 12.5 35 17.65 35 24C35 30.35 29.85 35.5 23.5 35.5C21.46 35.5 19.54 34.97 17.88 34.05L12 35.5L13.72 30.58C12.64 28.67 12 26.44 12 24Z" fill="white"/>
                                    <path d="M19 19.5H28L19 28.5H28" stroke="#0068FF" stroke-width="2.5" stroke-linecap="round" stroke-linejoin="round"/>
                                </svg>
                            </div>
                            <span class="inline-flex items-center px-2 py-0.5 rounded-full text-[11px] font-semibold bg-blue-50 text-blue-700 mb-2">
                                Hỗ trợ nhanh 24/7
                            </span>
                            <h3 class="text-sm sm:text-base font-bold text-slate-900 mb-1 group-hover:text-blue-600 transition-colors">Zalo CSKH</h3>
                            <p class="text-xs text-slate-500 mb-4 leading-relaxed">Tư vấn trực tiếp, hướng dẫn kỹ thuật & giải đáp thắc mắc</p>
                        </div>
                        <div class="pt-3 border-t border-slate-100 flex items-center justify-center text-blue-600 font-bold text-xs sm:text-sm">
                            <span>0356130399</span>
                            <svg class="w-4 h-4 ml-1.5 transform group-hover:translate-x-1 transition-transform" fill="none" stroke="currentColor" viewBox="0 0 24 24">
                                <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2.5" d="M14 5l7 7m0 0l-7 7m7-7H3"/>
                            </svg>
                        </div>
                    </a>

                    <!-- Facebook Fanpage -->
                    <a href="https://www.facebook.com/easycheckvn" target="_blank" rel="noopener noreferrer"
                       class="group flex flex-col justify-between p-6 rounded-2xl border border-slate-200 bg-white hover:border-indigo-400 hover:shadow-md hover:-translate-y-0.5 transition-all duration-200 text-center">
                        <div class="flex flex-col items-center">
                            <div class="w-12 h-12 rounded-xl bg-indigo-50 text-[#1877F2] flex items-center justify-center mb-3 group-hover:scale-105 transition-transform shadow-sm">
                                <svg class="w-7 h-7" viewBox="0 0 48 48" fill="none" xmlns="http://www.w3.org/2000/svg">
                                    <rect width="48" height="48" rx="10" fill="#1877F2"/>
                                    <path d="M29 25.5H24.5V36H19.5V25.5H17V21H19.5V17.8C19.5 15.2 21.1 13.5 24.2 13.5H28V17.8H25.7C24.5 17.8 24.5 18.4 24.5 19.3V21H28.5L29 25.5Z" fill="white"/>
                                </svg>
                            </div>
                            <span class="inline-flex items-center px-2 py-0.5 rounded-full text-[11px] font-semibold bg-indigo-50 text-indigo-700 mb-2">
                                Trang cộng đồng
                            </span>
                            <h3 class="text-sm sm:text-base font-bold text-slate-900 mb-1 group-hover:text-indigo-600 transition-colors">Fanpage Facebook</h3>
                            <p class="text-xs text-slate-500 mb-4 leading-relaxed">Tin tức, hướng dẫn sử dụng & cập nhật tính năng mới</p>
                        </div>
                        <div class="pt-3 border-t border-slate-100 flex items-center justify-center text-indigo-600 font-bold text-xs sm:text-sm">
                            <span>facebook.com/easycheckvn</span>
                            <svg class="w-4 h-4 ml-1.5 transform group-hover:translate-x-1 transition-transform" fill="none" stroke="currentColor" viewBox="0 0 24 24">
                                <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2.5" d="M14 5l7 7m0 0l-7 7m7-7H3"/>
                            </svg>
                        </div>
                    </a>
                </div>

                <!-- Frequently Asked Questions (FAQ) -->
                <div>
                    <h2 class="text-xl font-bold text-slate-900 mb-6 flex items-center">
                        <span class="mr-2">💡</span> Các câu hỏi thường gặp (FAQ)
                    </h2>

                    <div class="space-y-4">
                                                    <div class="p-5 rounded-xl border border-slate-200 bg-white">
                                <h3 class="font-bold text-slate-900 text-sm sm:text-base mb-2">
                                    1. Làm thế nào để học sinh tham gia vào lớp học?
                                </h3>
                                <p class="text-sm text-slate-600 leading-relaxed">
                                    Học sinh đăng nhập vào EasyConnect, chọn mục &quot;Tham gia lớp học&quot; và nhập Mã lớp học (Class Code) do giáo viên cung cấp. Sau khi nhập mã, học sinh sẽ vào ngay không gian lớp học để làm bài kiểm tra và nộp bài tập.
                                </p>
                            </div>
                                                    <div class="p-5 rounded-xl border border-slate-200 bg-white">
                                <h3 class="font-bold text-slate-900 text-sm sm:text-base mb-2">
                                    2. Học sinh nộp bài tập và làm bài kiểm tra trắc nghiệm (Quiz) như thế nào?
                                </h3>
                                <p class="text-sm text-slate-600 leading-relaxed">
                                    Trong giao diện lớp học, học sinh vào mục &quot;Bài tập&quot; để xem yêu cầu, tải bài làm lên và nhận chấm điểm từ giáo viên. Với bài thi trắc nghiệm Quiz, học sinh làm bài trực tiếp trên hệ thống với đồng hồ đếm giờ máy chủ authoritative, bài làm được lưu liên tục và chấm điểm tự động ngay khi nộp.
                                </p>
                            </div>
                                                    <div class="p-5 rounded-xl border border-slate-200 bg-white">
                                <h3 class="font-bold text-slate-900 text-sm sm:text-base mb-2">
                                    3. Giáo viên tạo lớp học, chia sẻ mã tham gia và quản lý học sinh như thế nào?
                                </h3>
                                <p class="text-sm text-slate-600 leading-relaxed">
                                    Thầy cô đăng nhập tài khoản Giáo viên, vào mục &quot;Lớp học&quot; → &quot;Tạo lớp học mới&quot;. Hệ thống sẽ cấp một Mã lớp riêng biệt để gửi cho học sinh tham gia. Thầy cô có toàn quyền quản lý danh sách học sinh, ghi nhận xét, giao bài tập, chia sẻ tài liệu và tổ chức thi trực tuyến.
                                </p>
                            </div>
                                            </div>
                </div>

                <!-- Footer Navigation -->
                <div class="mt-12 pt-6 border-t border-slate-200 flex flex-wrap items-center justify-between gap-4 text-xs text-slate-500">
                    <RouterLink to="/" class="text-blue-600 font-bold hover:underline">&larr; Quay lại Trang chủ EasyConnect</RouterLink>
                    <div class="flex flex-wrap gap-x-4 gap-y-2">
                        <RouterLink to="/faq" class="hover:underline">Hỏi đáp (FAQ)</RouterLink>
                        <RouterLink to="/privacy-policy" class="hover:underline">Chính sách bảo mật</RouterLink>
                        <RouterLink to="/terms-of-service" class="hover:underline">Điều khoản dịch vụ</RouterLink>
                        <RouterLink to="/data-deletion" class="hover:underline">Xóa dữ liệu</RouterLink>
                    </div>
                </div>
            </article>
        </div>
    </main>
  </div>
</template>

<template>
  <div class="ec-public-copy text-slate-700">
    <!-- Top Navigation Breadcrumb -->
    <div class="bg-white border-b border-slate-200 py-3">
        <div class="max-w-6xl mx-auto px-4 sm:px-6 lg:px-8 flex items-center justify-between text-xs text-slate-500">
            <nav aria-label="Breadcrumb" class="flex items-center space-x-2">
                <RouterLink to="/" class="hover:text-blue-600 transition-colors">Trang chủ</RouterLink>
                <span>&rsaquo;</span>
                <span class="text-slate-800 font-semibold">Dành cho Học sinh</span>
            </nav>
            <RouterLink to="/" class="text-blue-600 font-bold hover:underline flex items-center">
                <span>&larr; Về trang chủ</span>
            </RouterLink>
        </div>
    </div>

    <!-- Hero Section -->
    <section class="py-12 sm:py-16 bg-gradient-to-b from-indigo-50/60 to-white border-b border-slate-200/60 text-center">
        <div class="max-w-4xl mx-auto px-4 sm:px-6 lg:px-8">
            <div class="inline-flex items-center gap-2 px-3 py-1.5 rounded-full bg-indigo-100 text-indigo-700 text-xs font-bold uppercase tracking-wider mb-4">
                <span>CỔNG HỌC TẬP THÔNG MINH</span>
            </div>
            <h1 class="text-3xl sm:text-4xl lg:text-5xl font-extrabold text-slate-900 tracking-tight mb-4">
                EasyConnect dành cho Học sinh
            </h1>
            <p class="text-base sm:text-lg text-slate-600 max-w-2xl mx-auto">
                Mọi bài học, tài liệu, bài tập và kỳ thi của bạn gói gọn trong một không gian học tập số tiện lợi, công bằng và bảo mật.
            </p>
        </div>
    </section>

    <!-- Core Student Capabilities -->
    <main class="py-12 max-w-5xl mx-auto px-4 sm:px-6 lg:px-8 space-y-12">
        <section class="grid grid-cols-1 md:grid-cols-2 gap-8 items-center">
            <div>
                <h2 class="text-2xl font-bold text-slate-900 mb-4">Học sinh làm được gì trên EasyConnect?</h2>
                <ul class="space-y-4 text-slate-700 text-sm sm:text-base">
                    <li class="flex items-start gap-3">
                        <span class="w-6 h-6 rounded-full bg-blue-100 text-blue-600 flex items-center justify-center shrink-0 font-bold text-xs mt-0.5">1</span>
                        <span><strong class="text-slate-900">Vào lớp nhanh chóng:</strong> Nhập mã tham gia 6 ký tự do giáo viên cấp để cập nhật ngay vào danh sách lớp.</span>
                    </li>
                    <li class="flex items-start gap-3">
                        <span class="w-6 h-6 rounded-full bg-blue-100 text-blue-600 flex items-center justify-center shrink-0 font-bold text-xs mt-0.5">2</span>
                        <span><strong class="text-slate-900">Thi trực tuyến minh bạch:</strong> Làm bài kiểm tra trắc nghiệm với thời hạn do máy chủ kiểm soát (Authoritative Timer) và trộn đề ngẫu nhiên.</span>
                    </li>
                    <li class="flex items-start gap-3">
                        <span class="w-6 h-6 rounded-full bg-blue-100 text-blue-600 flex items-center justify-center shrink-0 font-bold text-xs mt-0.5">3</span>
                        <span><strong class="text-slate-900">Nộp bài tập về nhà:</strong> Đính kèm câu trả lời hoặc file tài liệu, xem điểm số và nhận xét chi tiết của thầy cô.</span>
                    </li>
                    <li class="flex items-start gap-3">
                        <span class="w-6 h-6 rounded-full bg-blue-100 text-blue-600 flex items-center justify-center shrink-0 font-bold text-xs mt-0.5">4</span>
                        <span><strong class="text-slate-900">Theo dõi lộ trình & tiến độ:</strong> Xem bảng tin lớp học, tải tài liệu bài giảng và theo dõi các cột mốc đã hoàn thành.</span>
                    </li>
                </ul>
            </div>
            <div class="bg-gradient-to-br from-indigo-500 to-blue-600 p-8 rounded-3xl text-white shadow-xl">
                <div class="text-xs uppercase tracking-widest text-indigo-200 font-bold mb-2">Trải nghiệm học sinh</div>
                <h3 class="text-2xl font-bold mb-4">Học tập chủ động trên mọi thiết bị</h3>
                <p class="text-sm text-indigo-100 leading-relaxed mb-6">
                    Không lo quên lịch học hay thất lạc đề bài. Toàn bộ tài liệu, thông báo và lịch nộp bài tập được cập nhật tức thời trên điện thoại hoặc máy tính của bạn.
                </p>
                <RouterLink to="/login" class="inline-block px-5 py-2.5 rounded-xl bg-white text-indigo-700 font-bold text-sm shadow hover:bg-indigo-50 transition-all">
                    Vào cổng học sinh &rarr;
                </RouterLink>
            </div>
        </section>

        <!-- FAQs -->
        <section class="bg-white rounded-2xl p-6 sm:p-8 shadow-sm border border-slate-200/80">
            <h2 class="text-2xl font-bold text-slate-900 mb-6">Câu hỏi thường gặp của học sinh</h2>
            <div class="space-y-4">
                                    <div class="border border-slate-200 rounded-xl p-5">
                        <h3 class="font-bold text-slate-900 text-base mb-1">Học sinh tham gia lớp học trên EasyConnect như thế nào?</h3>
                        <p class="text-sm text-slate-600 leading-relaxed">Học sinh đăng nhập vào tài khoản học sinh hoặc nhập mã tham gia lớp học gồm 6 ký tự do giáo viên/trung tâm cung cấp để vào lớp học ngay tức thì mà không cần cài đặt phần mềm phức tạp.</p>
                    </div>
                                    <div class="border border-slate-200 rounded-xl p-5">
                        <h3 class="font-bold text-slate-900 text-base mb-1">Học sinh có thể làm bài kiểm tra trực tuyến trên điện thoại không?</h3>
                        <p class="text-sm text-slate-600 leading-relaxed">Có. EasyConnect tối ưu hoàn hảo cho điện thoại thông minh qua chuẩn Progressive Web App (PWA). Giao diện làm bài trực quan, tự động lưu câu trả lời (autosave) và đếm giờ máy chủ minh bạch.</p>
                    </div>
                            </div>
        </section>
    </main>
  </div>
</template>

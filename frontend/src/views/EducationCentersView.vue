<template>
  <div class="ec-public-copy text-slate-700">
    <!-- Top Navigation Breadcrumb -->
    <div class="bg-white border-b border-slate-200 py-3">
        <div class="max-w-6xl mx-auto px-4 sm:px-6 lg:px-8 flex items-center justify-between text-xs text-slate-500">
            <nav aria-label="Breadcrumb" class="flex items-center space-x-2">
                <RouterLink to="/" class="hover:text-blue-600 transition-colors">Trang chủ</RouterLink>
                <span>&rsaquo;</span>
                <span class="text-slate-800 font-semibold">Trung tâm Giáo dục</span>
            </nav>
            <RouterLink to="/" class="text-blue-600 font-bold hover:underline flex items-center">
                <span>&larr; Về trang chủ</span>
            </RouterLink>
        </div>
    </div>

    <!-- Hero Section -->
    <section class="py-12 sm:py-16 bg-gradient-to-b from-slate-50 to-white border-b border-slate-200/60 text-center">
        <div class="max-w-4xl mx-auto px-4 sm:px-6 lg:px-8">
            <div class="inline-flex items-center gap-2 px-3 py-1.5 rounded-full bg-slate-200 text-slate-800 text-xs font-bold uppercase tracking-wider mb-4">
                <span>DÀNH CHO ĐƠN VỊ ĐÀO TẠO</span>
            </div>
            <h1 class="text-3xl sm:text-4xl lg:text-5xl font-extrabold text-slate-900 tracking-tight mb-4">
                Giải pháp tổ chức lớp học và thi cử chuyên nghiệp
            </h1>
            <p class="text-base sm:text-lg text-slate-600 max-w-2xl mx-auto">
                Tối ưu hóa quy trình quản lý bài tập, ngân hàng đề thi và kiểm tra trực tuyến, xây dựng môi trường học tập minh bạch, hiện đại và hoàn toàn độc lập.
            </p>
        </div>
    </section>

    <!-- Center Features -->
    <main class="py-12 max-w-5xl mx-auto px-4 sm:px-6 lg:px-8 space-y-12">
        <div class="grid grid-cols-1 md:grid-cols-3 gap-6">
            <div class="bg-white rounded-2xl p-6 border border-slate-200 shadow-sm">
                <div class="w-10 h-10 rounded-lg bg-blue-100 text-blue-600 flex items-center justify-center font-bold mb-4">
                    1
                </div>
                <h3 class="text-lg font-bold text-slate-900 mb-2">Tổ chức lớp học số tức thì</h3>
                <p class="text-sm text-slate-600 leading-relaxed">
                    Khởi tạo lớp học nhanh chóng với mã tham gia 6 ký tự. Dễ dàng chia sẻ tài liệu bài giảng, giao bài tập về nhà và thu bài trực tiếp trên hệ thống EasyConnect.
                </p>
            </div>

            <div class="bg-white rounded-2xl p-6 border border-slate-200 shadow-sm">
                <div class="w-10 h-10 rounded-lg bg-indigo-100 text-indigo-600 flex items-center justify-center font-bold mb-4">
                    2
                </div>
                <h3 class="text-lg font-bold text-slate-900 mb-2">Khảo thí bảo mật & Chống gian lận</h3>
                <p class="text-sm text-slate-600 leading-relaxed">
                    Tổ chức kiểm tra trắc nghiệm với snapshot đề thi bất biến và đồng hồ máy chủ độc lập (Authoritative Server Timer). Chấm điểm tự động và xuất báo cáo ma trận điểm tức thì.
                </p>
            </div>

            <div class="bg-white rounded-2xl p-6 border border-slate-200 shadow-sm">
                <div class="w-10 h-10 rounded-lg bg-emerald-100 text-emerald-600 flex items-center justify-center font-bold mb-4">
                    3
                </div>
                <h3 class="text-lg font-bold text-slate-900 mb-2">Phân quyền chặt chẽ & Hoạt động độc lập</h3>
                <p class="text-sm text-slate-600 leading-relaxed">
                    Bảo mật dữ liệu tối đa với Signed ULID và hệ thống Authorization Policy độc lập. Nền tảng hoạt động độc lập, không phụ thuộc vào bất kỳ hệ thống quản trị bên ngoài nào.
                </p>
            </div>
        </div>

        <!-- FAQs -->
        <section class="bg-white rounded-2xl p-6 sm:p-8 shadow-sm border border-slate-200/80">
            <h2 class="text-2xl font-bold text-slate-900 mb-6">Câu hỏi thường gặp của trung tâm</h2>
            <div class="space-y-4">
                                    <div class="border border-slate-200 rounded-xl p-5">
                        <h3 class="font-bold text-slate-900 text-base mb-1">Trung tâm giáo dục có thể sử dụng EasyConnect để quản lý lớp học và thi cử không?</h3>
                        <p class="text-sm text-slate-600 leading-relaxed">Có. EasyConnect cung cấp đầy đủ công cụ để giáo viên và trung tâm tổ chức lớp học, phân phối bài giảng, giao bài tập về nhà và tổ chức các kỳ thi trắc nghiệm trực tuyến có đồng hồ máy chủ bảo mật.</p>
                    </div>
                                    <div class="border border-slate-200 rounded-xl p-5">
                        <h3 class="font-bold text-slate-900 text-base mb-1">Hệ thống có giúp giảm tải cho giáo viên và bộ phận quản lý lớp không?</h3>
                        <p class="text-sm text-slate-600 leading-relaxed">Có. Với tính năng chấm bài trắc nghiệm tự động, thống kê điểm số ma trận tức thì và mã lớp học tiện lợi, thầy cô và đơn vị đào tạo tiết kiệm đáng kể thời gian quản lý thủ công.</p>
                    </div>
                            </div>
        </section>
    </main>
  </div>
</template>

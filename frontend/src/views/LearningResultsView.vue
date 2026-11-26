<template>
  <div class="ec-public-copy text-slate-700">
    <!-- Top Navigation Breadcrumb -->
    <div class="bg-white border-b border-slate-200 py-3">
        <div class="max-w-6xl mx-auto px-4 sm:px-6 lg:px-8 flex items-center justify-between text-xs text-slate-500">
            <nav aria-label="Breadcrumb" class="flex items-center space-x-2">
                <RouterLink to="/" class="hover:text-blue-600 transition-colors">Trang chủ</RouterLink>
                <span>&rsaquo;</span>
                <RouterLink to="/tinh-nang" class="hover:text-blue-600 transition-colors">Tính năng</RouterLink>
                <span>&rsaquo;</span>
                <span class="text-slate-800 font-semibold">Kết quả học tập</span>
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
                <span>ĐÁNH GIÁ CHẤT LƯỢNG</span>
            </div>
            <h1 class="text-3xl sm:text-4xl lg:text-5xl font-extrabold text-slate-900 tracking-tight mb-4">
                Tra cứu Kết quả Học tập & Nhận xét Định kỳ
            </h1>
            <p class="text-base sm:text-lg text-slate-600 max-w-2xl mx-auto">
                Bảng điểm chi tiết, ma trận điểm số bài thi và nhận xét tiến bộ được lưu trữ hệ thống hóa, hỗ trợ đánh giá toàn diện năng lực học sinh.
            </p>
        </div>
    </section>

    <!-- Details Section -->
    <main class="py-12 max-w-5xl mx-auto px-4 sm:px-6 lg:px-8 space-y-12">
        <div class="grid grid-cols-1 md:grid-cols-3 gap-6">
            <div class="bg-white rounded-2xl p-6 border border-slate-200 shadow-sm">
                <h3 class="font-bold text-slate-900 text-lg mb-2">Chấm điểm tự động minh bạch</h3>
                <p class="text-sm text-slate-600 leading-relaxed">
                    Các bài kiểm tra Quiz trắc nghiệm được chấm tự động ngay khi thí sinh nộp bài, đối chiếu với bản snapshot đề thi đóng băng trên máy chủ.
                </p>
            </div>
            <div class="bg-white rounded-2xl p-6 border border-slate-200 shadow-sm">
                <h3 class="font-bold text-slate-900 text-lg mb-2">Phân tích kỹ năng chi tiết</h3>
                <p class="text-sm text-slate-600 leading-relaxed">
                    Theo dõi điểm số theo từng cấu phần (từ vựng, ngữ pháp, đọc hiểu, viết luận...) giúp xác định đúng điểm mạnh và nội dung cần bồi dưỡng thêm.
                </p>
            </div>
            <div class="bg-white rounded-2xl p-6 border border-slate-200 shadow-sm">
                <h3 class="font-bold text-slate-900 text-lg mb-2">Nhận xét của giáo viên</h3>
                <p class="text-sm text-slate-600 leading-relaxed">
                    Lưu trữ lịch sử phản hồi và nhận xét định kỳ từ giáo viên đứng lớp, tạo nên kênh trao đổi hai chiều gần gũi giữa nhà trường và gia đình.
                </p>
            </div>
        </div>

        <!-- FAQs -->
        <section class="bg-white rounded-2xl p-6 sm:p-8 shadow-sm border border-slate-200/80">
            <h2 class="text-2xl font-bold text-slate-900 mb-6">Câu hỏi thường gặp về Kết quả học tập</h2>
            <div class="space-y-4">
                                    <div class="border border-slate-200 rounded-xl p-5">
                        <h3 class="font-bold text-slate-900 text-base mb-1">Học sinh và phụ huynh xem điểm bài thi trên EasyConnect như thế nào?</h3>
                        <p class="text-sm text-slate-600 leading-relaxed">Ngay sau khi học sinh nộp bài thi Quiz trắc nghiệm hoặc giáo viên công bố điểm bài tập, kết quả điểm số, điểm tối đa, ngày thi và nhận xét được lưu trữ và hiển thị trực tiếp tại mục Kết quả học tập.</p>
                    </div>
                                    <div class="border border-slate-200 rounded-xl p-5">
                        <h3 class="font-bold text-slate-900 text-base mb-1">Giáo viên có thể ghi nhận xét định kỳ cho học sinh không?</h3>
                        <p class="text-sm text-slate-600 leading-relaxed">Có. Hệ thống hỗ trợ giáo viên ghi nhận xét đánh giá định kỳ theo từng giai đoạn học tập, lưu trữ lịch sử nhận xét xuyên suốt để phụ huynh theo dõi sự tiến bộ của con.</p>
                    </div>
                            </div>
        </section>
    </main>
  </div>
</template>

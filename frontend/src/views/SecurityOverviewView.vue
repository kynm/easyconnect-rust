<template>
  <div class="ec-public-copy text-slate-700">
    <!-- Top Bar Navigation Breadcrumb -->
    <div class="bg-white border-b border-slate-200 py-3">
        <div class="max-w-5xl mx-auto px-4 sm:px-6 lg:px-8 flex items-center justify-between text-xs text-slate-500">
            <nav aria-label="Breadcrumb" class="flex items-center space-x-2">
                <RouterLink to="/" class="hover:text-blue-600 transition-colors">Trang chủ</RouterLink>
                <span>&rsaquo;</span>
                <span class="text-slate-800 font-semibold">Bảo mật dữ liệu</span>
            </nav>
            <RouterLink to="/" class="text-blue-600 font-bold hover:underline flex items-center">
                <span>&larr; Về trang chủ</span>
            </RouterLink>
        </div>
    </div>

    <!-- Main Content Container -->
    <main class="min-h-screen bg-slate-50 py-12">
        <article class="max-w-4xl mx-auto px-4 sm:px-6 lg:px-8 space-y-10">

            <!-- Hero Header -->
            <header class="bg-white rounded-3xl p-8 sm:p-12 border border-slate-200/90 shadow-sm text-center space-y-4">
                <div class="inline-flex items-center gap-2 px-3 py-1 rounded-full bg-emerald-50 border border-emerald-200/80">
                    <span class="w-2 h-2 rounded-full bg-emerald-600"></span>
                    <span class="text-xs font-bold text-emerald-700 tracking-wide uppercase">TIÊU CHUẨN AN TOÀN HỌC ĐƯỜNG</span>
                </div>
                <h1 class="text-3xl sm:text-5xl font-black text-slate-900 tracking-tight leading-tight">
                    Bảo mật & Quyền riêng tư
                </h1>
                <!-- Direct Answer for GEO / AEO -->
                <p class="text-base sm:text-lg text-slate-700 font-medium max-w-3xl mx-auto leading-relaxed text-left bg-emerald-50/70 p-5 rounded-2xl border border-emerald-100">
                    <strong>EasyConnect bảo vệ dữ liệu như thế nào?</strong> Hệ thống ứng dụng kiến trúc bảo mật đa tầng: các đường dẫn đến tài nguyên dùng mã định danh công khai ULID kết hợp chính sách phân quyền (Authorization Policies) để ngăn chặn nguy cơ duyệt đối tượng trái phép (IDOR); đề kiểm tra được đóng băng Snapshot bất biến khi bắt đầu thi; đồng hồ tính giờ do máy chủ kiểm soát trực tiếp và cam kết không chia sẻ dữ liệu cá nhân học sinh trái phép cho bên thứ ba.
                </p>
            </header>

            <!-- Pillar 1: ULID vs IDOR -->
            <section class="bg-white rounded-3xl p-8 border border-slate-200/90 shadow-sm space-y-4">
                <div class="flex items-center gap-3">
                    <div class="w-10 h-10 rounded-2xl bg-blue-50 text-blue-600 flex items-center justify-center font-bold text-lg">
                        🛡️
                    </div>
                    <div>
                        <span class="text-xs font-bold text-blue-600 uppercase">TRỤ CỘT 1</span>
                        <h2 class="text-xl font-bold text-slate-900">Định danh ULID & Kiểm soát phân quyền tài nguyên</h2>
                    </div>
                </div>
                <div class="text-slate-600 text-sm leading-relaxed space-y-2 pt-2">
                    <p>Mỗi yêu cầu tới tài nguyên cần được kiểm tra quyền, kể cả khi người dùng đã biết định danh của tài nguyên đó.</p>
                    <p>
                        Đường dẫn của lớp học, bài giảng và đề thi dùng mã định danh công khai <strong>ULID</strong>. Máy chủ kiểm tra quyền truy cập đối tượng theo tài khoản, workspace và quan hệ với tài nguyên.
                    </p>
                </div>
            </section>

            <!-- Pillar 2: Quiz Immutability Snapshot -->
            <section class="bg-white rounded-3xl p-8 border border-slate-200/90 shadow-sm space-y-4">
                <div class="flex items-center gap-3">
                    <div class="w-10 h-10 rounded-2xl bg-emerald-50 text-emerald-600 flex items-center justify-center font-bold text-lg">
                        🔒
                    </div>
                    <div>
                        <span class="text-xs font-bold text-emerald-600 uppercase">TRỤ CỘT 2</span>
                        <h2 class="text-xl font-bold text-slate-900">Snapshot Đề thi Bất biến (Immutability)</h2>
                    </div>
                </div>
                <div class="text-slate-600 text-sm leading-relaxed space-y-2 pt-2">
                    <p>
                        Khi học sinh bấm bắt đầu làm bài kiểm tra, EasyConnect lập tức tạo một bản sao độc lập (<strong>Snapshot đề thi</strong>) đóng băng toàn bộ nội dung câu hỏi, danh sách đáp án và trạng thái xáo trộn tại thời điểm đó.
                    </p>
                    <p>
                        Dù thầy cô có chỉnh sửa hoặc cập nhật lại câu hỏi gốc trong ngân hàng đề, đề thi của thí sinh đang làm bài vẫn hoàn toàn nguyên vẹn, đảm bảo tính khách quan và tính pháp lý minh bạch của điểm số.
                    </p>
                </div>
            </section>

            <!-- Pillar 3: Server Authoritative Timer -->
            <section class="bg-white rounded-3xl p-8 border border-slate-200/90 shadow-sm space-y-4">
                <div class="flex items-center gap-3">
                    <div class="w-10 h-10 rounded-2xl bg-amber-50 text-amber-600 flex items-center justify-center font-bold text-lg">
                        ⏱️
                    </div>
                    <div>
                        <span class="text-xs font-bold text-amber-600 uppercase">TRỤ CỘT 3</span>
                        <h2 class="text-xl font-bold text-slate-900">Đồng hồ Máy chủ Độc lập (Authoritative Server Timer)</h2>
                    </div>
                </div>
                <div class="text-slate-600 text-sm leading-relaxed space-y-2 pt-2">
                    <p>
                        Một vấn đề phổ biến trong thi trực tuyến là học sinh can thiệp đồng hồ trên điện thoại hoặc máy tính để kéo dài thời gian làm bài. EasyConnect kiểm soát thời hạn làm bài bằng cơ chế Authoritative Server Timer:
                    </p>
                    <ul class="list-disc list-inside space-y-1 pl-2">
                        <li>Thời gian bắt đầu, số phút còn lại và hạn chót nộp bài do máy chủ độc lập tính toán.</li>
                        <li>Đồng hồ trên giao diện người dùng chỉ đóng vai trò hiển thị trực quan. Mọi câu trả lời gửi về sau thời điểm hết giờ đều bị máy chủ từ chối tiếp nhận.</li>
                        <li>Cơ chế tự động nộp bài (Auto-submit) tự kích hoạt khi phiên thi kết thúc.</li>
                    </ul>
                </div>
            </section>

            <!-- Pillar 4: Privacy & Isolation -->
            <section class="bg-white rounded-3xl p-8 border border-slate-200/90 shadow-sm space-y-4">
                <div class="flex items-center gap-3">
                    <div class="w-10 h-10 rounded-2xl bg-purple-50 text-purple-600 flex items-center justify-center font-bold text-lg">
                        🤝
                    </div>
                    <div>
                        <span class="text-xs font-bold text-purple-600 uppercase">TRỤ CỘT 4</span>
                        <h2 class="text-xl font-bold text-slate-900">Quyền riêng tư & Cách ly dữ liệu Lớp học</h2>
                    </div>
                </div>
                <div class="text-slate-600 text-sm leading-relaxed space-y-2 pt-2">
                    <p>
                        EasyConnect tuân thủ các nguyên tắc bảo vệ quyền riêng tư nghiêm ngặt:
                    </p>
                    <ul class="list-disc list-inside space-y-1 pl-2">
                        <li><strong>Không quảng cáo & Không bán dữ liệu:</strong> Dữ liệu học sinh chỉ phục vụ công tác dạy học và trao đổi giữa giáo viên và học sinh.</li>
                        <li><strong>Bảo vệ phiên làm việc:</strong> Session cookies được bảo vệ bằng các cờ an toàn HttpOnly, Secure và SameSite=Lax.</li>
                        <li><strong>Quyền yêu cầu xóa dữ liệu:</strong> Người dùng có thể chủ động xóa tài khoản và dữ liệu liên quan bất cứ lúc nào theo hướng dẫn tại trang <RouterLink to="/data-deletion" class="text-blue-600 font-bold hover:underline">Yêu cầu xóa dữ liệu</RouterLink>.</li>
                    </ul>
                </div>
            </section>

            <!-- Footer Links -->
            <div class="pt-4 flex flex-col sm:flex-row items-center justify-center gap-4 text-sm font-semibold">
                <RouterLink to="/privacy-policy" class="text-slate-600 hover:text-blue-600">Xem Chính sách bảo mật &rarr;</RouterLink>
                <span class="text-slate-300 hidden sm:inline">&bull;</span>
                <RouterLink to="/terms-of-service" class="text-slate-600 hover:text-blue-600">Xem Điều khoản sử dụng &rarr;</RouterLink>
                <span class="text-slate-300 hidden sm:inline">&bull;</span>
                <RouterLink to="/support" class="text-slate-600 hover:text-blue-600">Trung tâm Hỗ trợ kỹ thuật &rarr;</RouterLink>
            </div>

        </article>
    </main>
  </div>
</template>

<template>
  <div class="ec-public-copy text-slate-700">
    <!-- Top Navigation Breadcrumb -->
    <div class="bg-white border-b border-slate-200/80 py-2.5">
        <div class="max-w-4xl mx-auto px-4 sm:px-6 lg:px-8 flex items-center justify-between text-xs text-slate-500">
            <nav aria-label="Breadcrumb" class="flex items-center space-x-2">
                <RouterLink to="/" class="hover:text-blue-600 transition-colors">Trang chủ</RouterLink>
                <span>&rsaquo;</span>
                <span class="text-slate-800 font-semibold">Yêu cầu xóa dữ liệu</span>
            </nav>
            <RouterLink to="/" class="text-blue-600 font-bold hover:underline flex items-center gap-1">
                <span>&larr; Về trang chủ</span>
            </RouterLink>
        </div>
    </div>

    <div class="min-h-screen bg-slate-50 py-12">
        <div class="max-w-4xl mx-auto px-4 sm:px-6 lg:px-8">
            <div class="bg-white shadow-sm rounded-2xl border border-slate-200 p-5 sm:p-12 break-words">
                <!-- Header -->
                <div class="border-b border-slate-200 pb-6 mb-8">
                    <div class="flex items-center space-x-3 mb-4">
                        <img src="/images/logo-ui.webp" alt="EasyConnect Logo" class="h-8 w-auto">
                        <span class="text-sm font-bold text-blue-600 uppercase tracking-wider">EasyConnect</span>
                    </div>
                    <h1 class="text-3xl font-black text-slate-900 tracking-tight">Hướng dẫn yêu cầu xóa dữ liệu (User Data Deletion)</h1>
                    <p class="mt-2 text-sm text-slate-500">Chính sách bảo đảm quyền được lãng quên (Right to be Forgotten) &bull; Domain: <span class="font-mono text-slate-700">connect.easycheck.io.vn</span></p>
                </div>

                <div class="prose prose-slate max-w-none text-slate-700 space-y-6 text-sm sm:text-base leading-relaxed">
                    <section>
                        <h2 class="text-xl font-bold text-slate-900 mb-3">1. Cam kết tôn trọng quyền riêng tư</h2>
                        <p>
                            Tại <strong>EasyConnect</strong>, chúng tôi tôn trọng quyền kiểm soát dữ liệu cá nhân của người dùng. Nếu bạn không còn nhu cầu sử dụng EasyConnect hoặc muốn hủy liên kết tài khoản Google và xóa toàn bộ dữ liệu định danh cá nhân liên quan, bạn có thể thực hiện theo các phương thức bên dưới.
                        </p>
                    </section>

                    <section>
                        <h2 class="text-xl font-bold text-slate-900 mb-3">2. Cách 1: Hủy liên kết Google trực tiếp từ Tài khoản Google của bạn</h2>
                        <p>Bạn có thể thu hồi quyền truy cập của EasyConnect vào tài khoản Google của mình bất cứ lúc nào:</p>
                        <ol class="list-decimal pl-5 space-y-2">
                            <li>Truy cập trang quản lý quyền ứng dụng Google của bạn tại: <a href="https://myaccount.google.com/permissions" target="_blank" rel="noopener noreferrer" class="text-blue-600 font-bold hover:underline">https://myaccount.google.com/permissions</a></li>
                            <li>Tìm kiếm ứng dụng <strong>"EasyConnect"</strong> trong danh sách các ứng dụng của bên thứ ba có quyền truy cập tài khoản.</li>
                            <li>Nhấp vào nút <strong>"Xóa quyền truy cập" (Remove Access)</strong> hoặc <strong>"Hủy liên kết"</strong>.</li>
                            <li>Sau khi thu hồi quyền, EasyConnect sẽ cần bạn cấp quyền lại khi dùng tính năng Google tương ứng.</li>
                        </ol>
                    </section>

                    <section>
                        <h2 class="text-xl font-bold text-slate-900 mb-3">3. Cách 2: Thu hồi phiên trong giao diện EasyConnect</h2>
                        <p>Nếu bạn đã đăng nhập vào hệ thống EasyConnect:</p>
                        <ul class="list-disc pl-5 space-y-2">
                            <li>Truy cập mục <strong>"Tài khoản"</strong> hoặc <strong>"Cài đặt"</strong> trên thanh điều hướng.</li>

                            <li>Nhấn <strong>"Đăng xuất"</strong> để lập tức thu hồi phiên làm việc (Session) trên máy chủ và xóa sạch cookie đăng nhập trên trình duyệt.</li>
                        </ul>
                    </section>

                    <section>
                        <h2 class="text-xl font-bold text-slate-900 mb-3">4. Cách 3: Gửi yêu cầu xóa vĩnh viễn toàn bộ dữ liệu qua Email</h2>
                        <p>Nếu bạn muốn xóa hoàn toàn hồ sơ tài khoản, thông tin Google sub, email, tên và toàn bộ nhật ký liên quan trên máy chủ:</p>
                        <div class="p-5 bg-blue-50/70 rounded-xl border border-blue-200 space-y-3">
                            <p class="font-semibold text-blue-900">Vui lòng gửi email đến bộ phận quản trị dữ liệu:</p>
                            <ul class="list-disc pl-5 text-blue-800 space-y-1 text-sm">
                                <li><strong>Địa chỉ nhận:</strong> <a href="mailto:support@easycheck.io.vn" class="underline font-bold">support@easycheck.io.vn</a> hoặc <a href="mailto:privacy@easycheck.io.vn" class="underline font-bold">privacy@easycheck.io.vn</a></li>
                                <li><strong>Tiêu đề:</strong> [Yêu cầu xóa dữ liệu EasyConnect] - Họ và tên người dùng</li>
                                <li><strong>Nội dung:</strong>
                                                                            Ghi rõ địa chỉ email của tài khoản cần xóa dữ liệu.
                                    </li>
                            </ul>
                        </div>
                    </section>

                    <section>
                        <h2 class="text-xl font-bold text-slate-900 mb-3">5. Quy trình xử lý và thời hạn cam kết</h2>
                        <p>
                            Sau khi tiếp nhận yêu cầu hợp lệ:
                        </p>
                        <ul class="list-disc pl-5 space-y-2">
                            <li>Hệ thống sẽ tiến hành xác minh quyền sở hữu tài khoản để đảm bảo an toàn, tránh trường hợp giả mạo.</li>
                            <li>Toàn bộ thông tin định danh (Tên, Email, Google Sub, Ảnh đại diện, Session Tokens) sẽ được xóa vĩnh viễn khỏi cơ sở dữ liệu hoạt động trong vòng <strong>7 đến 30 ngày làm việc</strong>.</li>
                            <li>Các dữ liệu rèn luyện học tập thuộc quyền quản lý của trường học / trung tâm đào tạo (như sổ điểm, hồ sơ học vụ) sẽ được bảo lưu theo quy định pháp luật hiện hành về lưu trữ hồ sơ giáo dục của đơn vị chủ quản.</li>
                            <li>Chúng tôi sẽ gửi email thông báo xác nhận hoàn tất quy trình xóa dữ liệu cho bạn.</li>
                        </ul>
                    </section>
                </div>

                <div class="mt-8 pt-6 border-t border-slate-200 flex flex-wrap items-center justify-between gap-4 text-xs text-slate-500">
                    <RouterLink to="/" class="text-blue-600 font-bold hover:underline">&larr; Quay lại Trang chủ EasyConnect</RouterLink>
                    <div class="flex flex-wrap gap-x-4 gap-y-2">
                        <RouterLink to="/privacy-policy" class="hover:underline">Chính sách bảo mật</RouterLink>
                        <RouterLink to="/terms-of-service" class="hover:underline">Điều khoản dịch vụ</RouterLink>
                        <RouterLink to="/support" class="hover:underline">Hỗ trợ khách hàng</RouterLink>
                    </div>
                </div>
            </div>
        </div>
    </div>
  </div>
</template>

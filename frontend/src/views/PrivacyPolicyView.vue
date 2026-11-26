<template>
  <div class="ec-public-copy text-slate-700">
    <!-- Top Navigation Breadcrumb -->
    <div class="bg-white border-b border-slate-200/80 py-2.5">
        <div class="max-w-4xl mx-auto px-4 sm:px-6 lg:px-8 flex items-center justify-between text-xs text-slate-500">
            <nav aria-label="Breadcrumb" class="flex items-center space-x-2">
                <RouterLink to="/" class="hover:text-blue-600 transition-colors">Trang chủ</RouterLink>
                <span>&rsaquo;</span>
                <span class="text-slate-800 font-semibold">Chính sách bảo mật</span>
            </nav>
            <RouterLink to="/" class="text-blue-600 font-bold hover:underline flex items-center gap-1">
                <span>&larr; Về trang chủ</span>
            </RouterLink>
        </div>
    </div>

    <div class="min-h-screen bg-slate-50 py-12">
        <div class="max-w-4xl mx-auto px-4 sm:px-6 lg:px-8">
            <div class="bg-white shadow-sm rounded-2xl border border-slate-200 p-8 sm:p-12">
                <!-- Header -->
                <div class="border-b border-slate-200 pb-6 mb-8">
                    <div class="flex items-center space-x-3 mb-4">
                        <img src="/images/logo-ui.webp" alt="EasyConnect Logo" class="h-8 w-auto">
                        <span class="text-sm font-bold text-blue-600 uppercase tracking-wider">EasyConnect Platform</span>
                    </div>
                    <h1 class="text-3xl font-black text-slate-900 tracking-tight">Chính sách bảo mật (Privacy Policy)</h1>
                    <p class="mt-2 text-sm text-slate-500">Cập nhật lần cuối: Ngày 10 tháng 10 năm 2026 &bull; Áp dụng cho website: <span class="font-mono text-slate-700">https://connect.easycheck.io.vn</span></p>
                </div>

                <div class="prose prose-slate max-w-none text-slate-700 space-y-6 text-sm sm:text-base leading-relaxed">
                    <section>
                        <h2 class="text-xl font-bold text-slate-900 mb-3">1. Giới thiệu tổng quan</h2>
                        <p>
                            Chào mừng bạn đến với <strong>EasyConnect</strong> (<a href="https://connect.easycheck.io.vn" class="text-blue-600 hover:underline">https://connect.easycheck.io.vn</a>), nền tảng quản lý học tập và kiểm tra trực tuyến độc lập dành cho giáo viên và học sinh.
                        </p>
                        <p>
                            Chúng tôi cam kết bảo vệ quyền riêng tư và dữ liệu cá nhân của người dùng, đặc biệt là thông tin liên quan đến trẻ em và học sinh. Chính sách này giải thích cách chúng tôi thu thập, sử dụng, lưu trữ và bảo vệ thông tin khi bạn sử dụng dịch vụ EasyConnect.
                        </p>
                    </section>

                    <section>
                        <h2 class="text-xl font-bold text-slate-900 mb-3">2. Dữ liệu chúng tôi thu thập</h2>
                        <p>EasyConnect chỉ thu thập các dữ liệu tối thiểu cần thiết để phục vụ mục đích quản lý học tập và kết nối:</p>
                        <ul class="list-disc pl-5 space-y-2">
                            <li><strong>Thông tin xác thực Google (Google Sign-In)</strong>: Khi bạn chọn "Đăng nhập với Google", chúng tôi chỉ yêu cầu quyền truy cập vào các phạm vi cơ bản (scopes): <code>openid</code>, <code>email</code>, <code>profile</code> (gồm họ tên, địa chỉ email, ảnh đại diện công khai và định danh Google <code>sub</code>). Quyền đăng nhập không cấp quyền truy cập Gmail, Drive, Lịch hoặc danh bạ. Kết nối Google Drive là thao tác cấp quyền riêng do giáo viên chủ động thực hiện.</li>
                                                                                        <li><strong>Dữ liệu học tập</strong>: Lớp học, kết quả kiểm tra, bài nộp và nhận xét của giáo viên.</li>
                                                        <li><strong>Thông tin kỹ thuật</strong>: Địa chỉ IP, chuỗi User-Agent, nhật ký hệ thống (Audit Logs) nhằm mục đích bảo mật, chống tấn công và xác minh tính toàn vẹn phiên làm việc. Mọi mật khẩu, token hay cookie nhạy cảm đều được lọc sạch trước khi ghi log.</li>
                        </ul>
                    </section>

                    <section>
                        <h2 class="text-xl font-bold text-slate-900 mb-3">3. Mục đích sử dụng dữ liệu</h2>
                        <p>Dữ liệu thu thập được sử dụng duy nhất cho các mục đích:</p>
                        <ul class="list-disc pl-5 space-y-2">
                            <li>Xác thực người dùng và duy trì phiên đăng nhập an toàn.</li>
                            <li>Liên kết chính xác học sinh với lớp học và thông tin học tập thông qua cơ chế xác thực server-side (chống tấn công thay đổi tham số IDOR).</li>
                            <li>Hiển thị kết quả rèn luyện, bảng điểm, bài tập và lịch học tập cho học sinh.</li>
                            <li>Hỗ trợ giáo viên trong việc quản lý khảo thí trực tuyến và xuất báo cáo giảng dạy.</li>
                            <li>Chúng tôi <strong>không bao giờ bán, cho thuê hoặc chia sẻ dữ liệu cá nhân cho bên thứ ba vì mục đích quảng cáo hoặc tiếp thị</strong>.</li>
                        </ul>
                    </section>

                    <section class="p-5 bg-blue-50/60 rounded-xl border border-blue-200">
                        <h2 class="text-xl font-bold text-blue-900 mb-3">4. Tuân thủ Chính sách Dữ liệu Người dùng của Dịch vụ Google API (Google API Services User Data Policy)</h2>
                        <p class="text-blue-950 font-medium mb-3">
                            Việc EasyConnect sử dụng và chuyển giao thông tin nhận được từ các API của Google cho bất kỳ ứng dụng nào khác sẽ tuân thủ nghiêm ngặt <a href="https://developers.google.com/terms/api-services-user-data-policy" target="_blank" rel="noopener noreferrer" class="underline font-bold text-blue-700">Chính sách Dữ liệu Người dùng của Dịch vụ Google API (Google API Services User Data Policy)</a>, bao gồm các yêu cầu về <strong>Sử dụng có giới hạn (Limited Use Requirements)</strong>:
                        </p>
                        <ul class="list-disc pl-5 space-y-2 text-blue-900 text-sm">
                            <li><strong>Chỉ sử dụng tối thiểu:</strong> Khi đăng nhập với Google, chúng tôi dùng các phạm vi cơ bản (<code>openid</code>, <code>email</code>, <code>profile</code>) để cung cấp tính năng xác thực đăng nhập người dùng hiển thị trực tiếp trên giao diện.</li>
                            <li><strong>Không dùng cho quảng cáo:</strong> Dữ liệu từ Google tuyệt đối không được sử dụng để phân phát quảng cáo, retargeting hoặc xây dựng hồ sơ tiếp thị thương mại.</li>
                            <li><strong>Không bán dữ liệu:</strong> Chúng tôi không chuyển giao, bán hoặc cấp quyền truy cập dữ liệu người dùng Google cho bất kỳ bên thứ ba, nhà môi giới dữ liệu hoặc đối tác quảng cáo nào.</li>
                            <li><strong>Không huấn luyện mô hình AI:</strong> Dữ liệu người dùng nhận được từ Google API không được sử dụng để đào tạo hoặc tinh chỉnh các mô hình học máy (Machine Learning) hoặc trí tuệ nhân tạo (AI) tổng quát.</li>
                            <li><strong>Giới hạn con người tiếp cận:</strong> Nhân viên của EasyConnect không đọc dữ liệu người dùng Google trừ khi có sự đồng ý rõ ràng của người dùng vì mục đích hỗ trợ kỹ thuật, hoặc vì lý do an ninh khẩn cấp theo yêu cầu luật pháp.</li>
                        </ul>
                    </section>

                    <section>
                        <h2 class="text-xl font-bold text-slate-900 mb-3">5. Chính sách Cookie và Lưu trữ phiên (Session Cookie)</h2>
                        <p>
                                                            EasyConnect sử dụng cookie phiên định danh <code>easyconnect_session</code> để duy trì đăng nhập an toàn trên nền tảng.
                                                    </p>
                        <ul class="list-disc pl-5 space-y-2">
                            <li><strong>HttpOnly</strong>: Ngăn chặn JavaScript phía client truy cập vào cookie, chống nguy cơ đánh cắp phiên qua tấn công XSS.</li>
                            <li><strong>Secure</strong>: Cookie chỉ được truyền qua giao thức mã hóa HTTPS an toàn.</li>
                            <li><strong>SameSite=Lax</strong>: Giới hạn việc gửi cookie trong yêu cầu từ trang khác.</li>
                            <li>Chúng tôi không lưu trữ Access Token hay ID Token trên URL trình duyệt hoặc LocalStorage không an toàn.</li>
                        </ul>
                    </section>

                    <section>
                        <h2 class="text-xl font-bold text-slate-900 mb-3">6. Bảo vệ dữ liệu trẻ em & học sinh</h2>
                        <p>
                                                            Dữ liệu học sinh được bảo vệ theo tài khoản và quyền thành viên lớp học. Đăng nhập bằng Google không tự động cấp quyền xem dữ liệu của học sinh khác.
                                                    </p>
                    </section>

                    <section>
                        <h2 class="text-xl font-bold text-slate-900 mb-3">7. Quyền của người dùng & Hướng dẫn xóa dữ liệu</h2>
                        <p>
                            Bạn có toàn quyền yêu cầu xem, chỉnh sửa hoặc xóa vĩnh viễn dữ liệu của mình trên EasyConnect bất cứ lúc nào. Bạn cũng có thể hủy liên kết tài khoản Google khỏi hệ thống.
                        </p>
                        <p>
                            Chi tiết quy trình và biểu mẫu yêu cầu xóa dữ liệu, vui lòng xem tại: <RouterLink to="/data-deletion" class="text-blue-600 font-bold hover:underline">Hướng dẫn xóa dữ liệu người dùng (Data Deletion)</RouterLink>.
                        </p>
                    </section>

                    <section>
                        <h2 class="text-xl font-bold text-slate-900 mb-3">8. Thông tin liên hệ về quyền riêng tư</h2>
                        <p>Nếu bạn có bất kỳ câu hỏi hoặc khiếu nại nào liên quan đến chính sách bảo mật:</p>
                        <div class="p-4 bg-slate-50 rounded-xl border border-slate-200 mt-2 space-y-1">
                            <div><strong>Đơn vị vận hành:</strong> EasyConnect Platform</div>
                                                        <div><strong>Cổng kết nối:</strong> <a href="https://connect.easycheck.io.vn" class="text-blue-600 hover:underline">https://connect.easycheck.io.vn</a></div>
                            <div><strong>Email bảo mật:</strong> <a href="mailto:privacy@easycheck.io.vn" class="text-blue-600 hover:underline">privacy@easycheck.io.vn</a> / <a href="mailto:support@easycheck.io.vn" class="text-blue-600 hover:underline">support@easycheck.io.vn</a></div>
                        </div>
                    </section>
                </div>

                <div class="mt-8 pt-6 border-t border-slate-200 flex flex-wrap items-center justify-between gap-4 text-xs text-slate-500">
                    <RouterLink to="/" class="text-blue-600 font-bold hover:underline">&larr; Quay lại Trang chủ EasyConnect</RouterLink>
                    <div class="flex flex-wrap gap-x-4 gap-y-2">
                        <RouterLink to="/terms-of-service" class="hover:underline">Điều khoản dịch vụ</RouterLink>
                        <RouterLink to="/data-deletion" class="hover:underline">Xóa dữ liệu</RouterLink>
                        <RouterLink to="/support" class="hover:underline">Hỗ trợ</RouterLink>
                    </div>
                </div>
            </div>
        </div>
    </div>
  </div>
</template>

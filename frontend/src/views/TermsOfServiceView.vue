<template>
  <div class="ec-public-copy text-slate-700">
    <!-- Top Navigation Breadcrumb -->
    <div class="bg-white border-b border-slate-200/80 py-2.5">
        <div class="max-w-4xl mx-auto px-4 sm:px-6 lg:px-8 flex items-center justify-between text-xs text-slate-500">
            <nav aria-label="Breadcrumb" class="flex items-center space-x-2">
                <RouterLink to="/" class="hover:text-blue-600 transition-colors">Trang chủ</RouterLink>
                <span>&rsaquo;</span>
                <span class="text-slate-800 font-semibold">Điều khoản dịch vụ</span>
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
                    <h1 class="text-3xl font-black text-slate-900 tracking-tight">Điều khoản dịch vụ (Terms of Service)</h1>
                    <p class="mt-2 text-sm text-slate-500">Hiệu lực từ ngày 10 tháng 10 năm 2026 &bull; Tên miền chính thức: <span class="font-mono text-slate-700">https://connect.easycheck.io.vn</span></p>
                </div>

                <div class="prose prose-slate max-w-none text-slate-700 space-y-6 text-sm sm:text-base leading-relaxed">
                    <section>
                        <h2 class="text-xl font-bold text-slate-900 mb-3">1. Chấp thuận các điều khoản</h2>
                        <p>
                            Bằng việc truy cập, đăng ký tài khoản hoặc sử dụng bất kỳ tính năng nào của nền tảng <strong>EasyConnect</strong> tại địa chỉ <a href="https://connect.easycheck.io.vn" class="text-blue-600 hover:underline">https://connect.easycheck.io.vn</a>, bạn đồng ý tuân thủ toàn bộ các điều khoản và điều kiện được nêu tại văn bản này. Nếu bạn không đồng ý với bất kỳ phần nào của điều khoản, vui lòng ngừng sử dụng dịch vụ.
                        </p>
                    </section>

                    <section>
                        <h2 class="text-xl font-bold text-slate-900 mb-3">2. Định danh tài khoản & Xác thực</h2>
                        <ul class="list-disc pl-5 space-y-2">
                            <li><strong>Xác thực bằng Email/Mật khẩu:</strong> Người dùng có trách nhiệm bảo mật mật khẩu tài khoản và thông báo ngay cho ban quản trị nếu nghi ngờ có sự xâm nhập trái phép.</li>
                            <li><strong>Xác thực Google (Sign in with Google):</strong> Khi liên kết tài khoản Google, bạn xác nhận rằng bạn là chủ sở hữu hợp pháp của tài khoản đó. Quyền đăng nhập chỉ sử dụng định danh xác thực tối thiểu (OpenID Connect) và không cấp quyền can thiệp vào hộp thư hay tài liệu Google của bạn.</li>
                                                        </ul>
                    </section>

                    <section>
                        <h2 class="text-xl font-bold text-slate-900 mb-3">3. Quy định sử dụng hợp pháp & Bảo mật hệ thống</h2>
                        <p>Khi sử dụng EasyConnect, người dùng cam kết:</p>
                        <ul class="list-disc pl-5 space-y-2">
                            <li>Không thực hiện hành vi can thiệp trái phép, đảo ngược mã nguồn, tấn công từ chối dịch vụ (DDoS) hoặc khai thác lỗ hổng bảo mật.</li>
                            <li>Không gian lận trong quá trình làm bài kiểm tra trực tuyến (sử dụng tiện ích can thiệp bộ đếm giờ máy chủ, đánh cắp đề kiểm tra).</li>
                            <li>Không giả mạo thông tin định danh hoặc thay đổi các tham số HTTP nhằm truy cập dữ liệu của học sinh hoặc lớp học khác (tấn công IDOR).</li>
                            <li>Không phát tán các nội dung có tính chất bạo lực, vi phạm thuần phong mỹ tục hoặc vi phạm pháp luật nước Cộng hòa Xã hội Chủ nghĩa Việt Nam.</li>
                        </ul>
                    </section>

                    <section>
                        <h2 class="text-xl font-bold text-slate-900 mb-3">4. Quyền sở hữu trí tuệ</h2>
                        <p>
                            Toàn bộ giao diện, hình ảnh, mã nguồn phần mềm, cơ sở dữ liệu và nhãn hiệu "EasyConnect" đều thuộc quyền sở hữu của ban phát triển EasyConnect. Người dùng không được sao chép hoặc phân phối lại mà không có sự đồng ý bằng văn bản.
                        </p>
                    </section>

                    <section>
                        <h2 class="text-xl font-bold text-slate-900 mb-3">5. Chấm dứt dịch vụ</h2>
                        <p>
                            Chúng tôi có quyền tạm ngừng hoặc khóa vĩnh viễn quyền truy cập của người dùng mà không cần báo trước nếu phát hiện có hành vi vi phạm nghiêm trọng các điều khoản bảo mật hoặc gây ảnh hưởng đến tính toàn vẹn của hệ thống.
                        </p>
                    </section>

                    <section>
                        <h2 class="text-xl font-bold text-slate-900 mb-3">6. Thay đổi điều khoản</h2>
                        <p>
                            EasyConnect có thể cập nhật Điều khoản dịch vụ này theo thời gian để phản ánh các cải tiến về tính năng hoặc tuân thủ quy định pháp luật mới. Phiên bản cập nhật sẽ được công bố công khai trên website.
                        </p>
                    </section>

                    <section>
                        <h2 class="text-xl font-bold text-slate-900 mb-3">7. Thông tin hỗ trợ pháp lý</h2>
                        <p>
                            Mọi thắc mắc về điều khoản dịch vụ, xin vui lòng gửi về: <a href="mailto:support@easycheck.io.vn" class="text-blue-600 hover:underline">support@easycheck.io.vn</a> hoặc truy cập trang <RouterLink to="/support" class="text-blue-600 hover:underline">Hỗ trợ khách hàng</RouterLink>.
                        </p>
                    </section>
                </div>

                <div class="mt-8 pt-6 border-t border-slate-200 flex flex-wrap items-center justify-between gap-4 text-xs text-slate-500">
                    <RouterLink to="/" class="text-blue-600 font-bold hover:underline">&larr; Quay lại Trang chủ EasyConnect</RouterLink>
                    <div class="flex flex-wrap gap-x-4 gap-y-2">
                        <RouterLink to="/privacy-policy" class="hover:underline">Chính sách bảo mật</RouterLink>
                        <RouterLink to="/data-deletion" class="hover:underline">Xóa dữ liệu</RouterLink>
                        <RouterLink to="/support" class="hover:underline">Hỗ trợ</RouterLink>
                    </div>
                </div>
            </div>
        </div>
    </div>
  </div>
</template>

# Chức năng còn thiếu khi chuyển sang EasyConnect Rust

Đường cơ sở ngày 26/11/2026, `develop` tại `9b3ec3f`. Đối chiếu [kiểm kê PHP](../../../easyconnect/docs/audit/FEATURE_INVENTORY.md), [quy tắc nghiệp vụ](../../../easyconnect/docs/audit/BUSINESS_RULES.md), [thao tác Livewire](livewire-actions.md) và [ma trận Production](../production-parity-matrix.md). Mỗi nhóm còn mở cho đến khi các thao tác có bằng chứng nghiệm thu qua điểm vào thông thường, dữ liệu PHP hiện hữu và các trường hợp từ chối quyền tương ứng.

## P0 trước chuyển đổi

- [ ] Workspace và tenant. Đối chiếu quyền khi đổi workspace/vai trò, đồng giáo viên, quản trị theo vai trò và ràng buộc tenant theo host. Nghiệm thu tên miền và danh sách origin chính xác trên sandbox.
- [ ] Tài khoản. Nghiệm thu gửi/nhận liên kết khôi phục qua SMTP. Chuyển đầy đủ xác minh email mới và đăng nhập Google quản trị theo quy tắc PHP.
- [ ] Nộp tệp. Tiếp tục đối chiếu danh mục định dạng và giới hạn theo gói của PHP, tải tệp lịch sử trên Drive, và thao tác nộp đồng thời trên nhiều thiết bị.
- [ ] Bài tự luận. Đối chiếu bài và tệp lịch sử trên Drive, hạn mức và giao diện quản lý đầy đủ của PHP.
- [ ] Khảo thí. Hoàn thiện giao diện ngoại lệ giờ/lượt theo học sinh, tạo đề nhanh và chế độ thi lại. Đối chiếu trả lời, chấm và xem lại các dạng câu ngoài trắc nghiệm, bao gồm dữ liệu chuyển từ PHP. Giữ snapshot bất biến và đồng hồ máy chủ.

## P1 hoàn tất tương đương nghiệp vụ

- [ ] Lớp học. Chọn workspace sở hữu, phân nhóm, lịch, đồng giáo viên, banner, QR, cấu hình link mời và danh sách thành viên. Đối chiếu vòng đời từ tham gia đến rời/xóa thành viên theo quyền.
- [ ] Bảng tin và học liệu. Sửa/xóa, ghim/ẩn bài, đính kèm, xuất bản và gỡ bài giảng/tài liệu, bộ lọc, xem trước và tải theo quyền.
- [ ] Lộ trình. Sửa, nhân bản, sắp thứ tự, lưu trữ giai đoạn và mục con, điều chỉnh danh sách được giao, đánh giá hàng loạt, xem lịch sử và gắn bài học, bài kiểm tra hoặc tài liệu.
- [ ] Kho câu hỏi và nhập đề. Sửa câu hỏi và nhóm, đa phương tiện, mẫu nhập, nội dung nhóm và công thức từ Word/Excel, đối chiếu bản nháp PHP và dọn nguồn theo hạn lưu trữ.
- [ ] Đề và kết quả. Sửa/sao chép/lưu trữ đề theo trạng thái, gỡ giao đề theo quyền, bù giờ/lượt, lọc thống kê, chấm thủ công và đối chiếu bảng điểm.
- [ ] Google Drive. Lưu học liệu hai chế độ, đọc tệp lịch sử, đồng bộ học sinh, học liệu, bài tập, bài thi, kết quả và tệp đính kèm. Thêm đồng bộ nền với checkpoint và retry. Nghiệm thu trao đổi mã, làm mới, thu hồi và ghi `class.json` với tài khoản sandbox.
- [ ] Gói, tên miền và VietQR. Gia hạn, nâng cấp, hủy đơn, thanh toán, biên nhận, hạn mức. Đối chiếu DNS, HTTPS, SSO và thương hiệu riêng bằng tên miền sandbox.
- [ ] Quản trị. Hoàn thiện thao tác giáo viên, quản trị viên, tenant, gói, đơn, thanh toán, báo cáo, CSV và nhật ký. Kiểm thử ma trận quyền chuyên biệt và đối chiếu phạm vi của cổng triển khai/rollback với quy trình G2.
- [ ] Thông báo và tác vụ nền. Hẹn giờ, hủy lịch, quy tắc nhắm người nhận, dọn nguồn nhập đề và đa phương tiện, đối soát Drive. Nghiệm thu VAPID và nhận thông báo thật trên các nền tảng hỗ trợ.
- [ ] Trang công khai và PWA. SEO theo URL, trạng thái đã đăng nhập, tenant branding, media công khai và rà soát các màn hình theo vai trò trên mobile/desktop.

## Đã triển khai trong workspace

- [x] Nộp bài tệp hoặc kết hợp văn bản và tệp. Kiểm tra định dạng, hạn nộp, người được giao và yêu cầu lặp. Lưu phiên bản và cấp quyền đọc riêng cho học sinh nộp bài hoặc giáo viên có quyền chấm.
- [x] Bài tự luận. Lưu nháp đề, kèm tệp, công bố, đóng nộp, chấm nháp theo phiên bản, đính kèm phản hồi và công bố điểm.
- [x] Câu thi điền đáp án tự chấm bằng danh sách đã lưu vào snapshot. Câu trả lời ngắn và tự luận lưu chữ, tự lưu qua tải lại, chấm theo câu, tổng hợp điểm và áp dụng chính sách công bố.
- [x] Tạo giai đoạn và mục lộ trình. Giao cả lớp hiện tại hoặc học sinh được chọn. Giáo viên chấm từng học sinh và lưu lịch sử. Học sinh xem mục được giao, tiến độ và đánh giá được công bố.
- [x] Gỡ học sinh khỏi lớp bằng trạng thái thành viên, giữ lịch sử điểm và bài nộp. Thao tác tuân theo quyền quản lý lớp và workspace.
- [x] Tạo bộ và nhóm đọc hiểu hoặc điền khuyết, gắn câu hỏi với một chỗ trống duy nhất. Nhập DOCX/XLSX/TXT/JSON, sửa và đổi thứ tự câu, xuất JSON, lưu/xóa nháp có kiểm tra phiên bản, xác nhận từng câu và chốt đề.
- [x] VietQR lấy người nhận từ cấu hình và số tiền từ đơn. Luồng mua, gia hạn, nâng cấp, hủy đơn, duyệt/từ chối theo quyền tài chính và xem biên nhận.
- [x] Cổng quản trị có quyền riêng cho duyệt đơn, quản lý gói, gửi thông báo và phân quyền. API khóa danh sách Super Admin đang hoạt động khi sửa vai trò và giữ tối thiểu một người.
- [x] Drive cá nhân có OAuth riêng, xác minh phiên với PKCE, làm mới và thu hồi quyền. Chủ lớp có thể ghi thông tin lớp vào `class.json` và mở thư mục kết quả.
- [x] Web Push có đăng ký từng thiết bị, worker nhận tác vụ từ thông báo quản trị, mã hóa và ký VAPID, thử lại lỗi tạm thời và xóa đăng ký hết hạn. PWA hiển thị thông báo chung để bảo vệ nội dung trên thiết bị dùng chung.
- [x] Sửa tiêu đề, hướng dẫn và thang điểm của bài tập chưa giao. Axum dùng cùng khóa hàng với thao tác giao bài và từ chối sửa sau khi đã giao.
- [x] Đặt giờ mở, đóng và chính sách công bố khi giao đề. Máy chủ dùng khung giờ của học sinh nếu có ngoại lệ, đồng thời giới hạn lượt thi theo giờ đóng. Cấu hình cũ tiếp tục dùng mặc định khi thiếu trường mới.
- [x] Trộn câu theo nhóm, trộn lựa chọn và lưu nội dung dùng chung vào snapshot của lượt. Làm bài, tải lại và xem lại đọc dữ liệu snapshot. Phổ điểm tổng hợp theo câu gốc để giữ đúng kết quả sau khi trộn. Màn hình phổ điểm có thao tác điều chỉnh điểm lượt đã nộp.
- [x] Xác thực CSRF cho thao tác ghi dùng phiên cookie. Vue lấy token từ phiên hiện tại và dùng cho cả JSON lẫn multipart.
- [x] Ghi nhớ đăng nhập bằng mật khẩu khi người dùng chọn. Phiên ghi nhớ dùng cookie riêng cho từng host và hết hạn sau 30 ngày.
- [x] Đặt lại mật khẩu bằng liên kết một lần, có hạn và thu hồi các phiên cũ. SMTP đã nối vào luồng yêu cầu qua `SMTP_URL` và `SMTP_FROM`. Còn nghiệm thu gửi/nhận thật bằng hộp thư sandbox. Liên kết mới dùng fragment để email và mã không nằm trong URL HTTP.
- [x] Kiểm tra TXT chính xác cho quyền sở hữu tên miền và giới hạn quản lý tên miền theo workspace hiện tại. Bước DNS cập nhật trạng thái xác minh. Kích hoạt HTTPS và đi qua Cloudflare/SSO vẫn cần môi trường sandbox và quy trình cung cấp tên miền.

Sau mỗi lát thay đổi, chạy `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets --locked -- -D warnings` và `cargo test --workspace --locked`. Với Vue, kiểm tra kiểu, Vitest, build và luồng trình duyệt có liên quan. Dữ liệu thử dùng staging. Các tích hợp EasyCheck đã loại theo AGENTS.md.

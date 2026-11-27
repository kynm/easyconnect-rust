# Hạng mục còn mở

| Ưu tiên | Hạng mục | Điều kiện để nghiệm thu |
|---|---|---|
| P0 | Workspace và tenant | Nghiệm thu quyền theo vai trò, đồng giáo viên và host trên tenant sandbox với dữ liệu tổng hợp. |
| P0 | Khảo thí và dữ liệu lịch sử | Đối chiếu đủ dạng câu, ngoại lệ giờ/lượt, cạnh tranh lưu/nộp và các lượt thi có từ trước. |
| P0 | Khôi phục bằng SMTP | Hộp thư và cấu hình sandbox để xác minh gửi, nhận và dùng liên kết một lần. |
| P1 | Ma trận giao diện gốc và quyền | Cần đối chiếu tiếp từng tab, trạng thái rỗng/lỗi, modal, vai trò học sinh và quản trị production theo phạm vi tài khoản được cấp. |
| P1 | Bộ lọc ngân hàng câu hỏi và lịch sử nhập đề | PHP hiện tìm theo nội dung hoặc tên bộ đề, lọc loại/độ khó hoặc môn/trạng thái, với sắp xếp ở lịch sử nhập đề. Hai màn Vue hiện thiếu các điều khiển này. Đối chiếu tiếp nhập/xuất JSON và nhập câu hỏi Excel qua đúng điểm vào. |
| P1 | Google OAuth, Drive, Web Push và VietQR | Cần cấu hình sandbox thích hợp và xác minh bên ngoài trên dữ liệu tổng hợp. |

[Sổ vấn đề hiện có](unresolved-issues.md) và [backlog nghiệp vụ](implementation-backlog.md) giữ chi tiết theo chức năng.

Đã đóng chênh lệch menu tài khoản trang chủ trên origin local và tên miền đối chiếu Rust. Ca xác minh tạo tài khoản giáo viên qua HTTPS, kiểm cookie, tải lại, mở menu hai kích thước, đăng xuất và đăng nhập lại.

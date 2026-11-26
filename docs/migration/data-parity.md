# Đối chiếu dữ liệu

| Dữ liệu | Hợp đồng cần giữ | Bằng chứng hiện có |
|---|---|---|
| Tài khoản và workspace | Giữ tài khoản cũ, xác thực hash Laravel, giữ thành viên và vai trò theo workspace | Unit test Bcrypt `$2y$`, Argon2id và kiểm thử đăng nhập/tạo tài khoản staging. Hai chiều đồng bộ quyền với dữ liệu thực tế còn cần đối chứng. |
| Session và hàng công việc | Bản Rust lưu session và hàng công việc của riêng ứng dụng | Hai migration cộng thêm trong `backend/migrations/`. Xem [kiểm tra khôi phục](DATA_VALIDATION.md). |
| Lớp, lời mời, bảng điểm, lộ trình | Giữ quan hệ thành viên, trạng thái, người sở hữu và dữ liệu học sinh trong phạm vi lớp | Năm test tích hợp bao gồm vòng đời lớp, lời mời, điểm và lộ trình. Cần đối chiếu dữ liệu chung giữa hai máy chủ cho tất cả trạng thái. |
| Bài tập và tệp nộp | Giữ hạn mở/nộp, học sinh được giao, điểm, phản hồi và các phiên bản tệp | Đã có bằng chứng SQLx/MySQL về giao và chấm bài dạng văn bản. Phiên bản tệp và bài tự luận còn chờ. |
| Khảo thí | Snapshot bất biến, thời gian do máy chủ quy định, câu hỏi và đáp án giữ nguyên cho từng lượt, công thức điểm và thời điểm công bố | Có test Rust cho lọc đáp án, lưu/nộp lại, điều chỉnh điểm, công bố và báo cáo. Đối chứng kết quả đủ dạng câu và các lượt được tạo trước cutover còn chờ. |
| Học liệu, ảnh và Drive | Quyền tải/xem trước, chính sách bảo mật tệp, dữ liệu Drive người dùng | Có test upload và Range 206. Chưa xác minh đồng bộ trên sandbox Drive. |
| Gói, thanh toán, đa tenant | Giữ lịch sử, hạn mức và phân tách tenant | Cần đối chứng theo dữ liệu staging và sandbox thanh toán. |

Lượt cập nhật UI dùng SQLite tổng hợp cho Laravel và MySQL staging cho Rust. Không cần thêm migration nghiệp vụ để áp dụng các thay đổi giao diện trong lượt này.

# Đối chiếu giao diện desktop và mobile

## Quan sát trực tiếp ngày 27/11/2026

Trong phiên Edge có vai trò giáo viên trên PHP, trang chủ hiện menu tài khoản với đường dẫn tới workspace, cài đặt, hướng dẫn cài và đăng xuất. Dashboard dẫn tới lớp, bài tập, nhập đề, câu hỏi, đề kiểm tra và học liệu. Trang danh sách lớp có ô tìm theo tên, môn hoặc mã. Lớp mẫu hiển thị bảng tin, tài liệu, bài tập, kiểm tra, thành viên và bảng điểm.

| Màn giáo viên gốc | Điều khiển và trạng thái quan sát được |
|---|---|
| `/teacher/assignments` | Danh mục bài tập tự luận và dự án. |
| `/teacher/quizzes` | Danh mục đề kiểm tra và kết quả. |
| `/teacher/exam-import` | Nhập tài liệu, tìm tên bộ đề, lọc môn học, lọc trạng thái và sắp xếp. |
| `/teacher/questions` | Tìm nội dung, lọc dạng và độ khó, nhập Excel/JSON, xuất JSON. |
| `/teacher/content` | Xuất bản, tìm theo học liệu/chủ đề/môn và lọc môn. |
| `/teacher/settings`, `/teacher/subscription` | Cài đặt kết nối, gia hạn và nâng cấp gói. Truy cập trực tiếp đường dẫn kết nối Drive đưa phiên giáo viên hiện tại về danh sách lớp. |

Vue đã bổ sung menu tài khoản trang chủ. Nút có vùng bấm 44 px, mở được bằng bàn phím và khôi phục focus khi đóng bằng Escape. Đường dẫn workspace dùng cổng `/app` theo phiên hiện tại. Ca trình duyệt kiểm link hồ sơ học sinh, quay về workspace và đăng xuất qua UI.

| Phạm vi | Kích thước | Kết quả |
|---|---|---|
| Hai màn hình giáo viên, hai màn hình học sinh và chi tiết lớp giáo viên | 360 × 800, 375 × 812, 390 × 844, 430 × 932, 768 × 1024, 1366 × 768, 1440 × 900, 1920 × 1080 | 40 ảnh Rust. Kiểm route, tiêu đề hiển thị và độ rộng trang. Thao tác thêm gồm menu, lưu trạng thái sidebar và cập nhật lớp qua tải lại. |
| Menu tài khoản học sinh trên trang chủ | 360 × 800 và 1440 × 900 | Mở panel, xác minh liên kết, đóng bằng Escape và xác minh focus. Đăng xuất và xác minh phiên không vào được workspace. |
| Menu tài khoản giáo viên trên tên miền Rust | 390 × 844 và 1440 × 900 | Xác minh đường dẫn cài đặt giáo viên, độ rộng trang, đóng bằng Escape, đăng xuất và đăng nhập lại. |
| Hướng dẫn PWA | Edge desktop và iPhone mô phỏng | Chọn hướng dẫn, poster, đóng hộp thoại và FAQ. Rust staging hiển thị URL của chính môi trường. |
| Trang chủ, đăng nhập, đăng ký, tính năng, cài đặt PWA và bảng giá công khai | Cùng 8 kích thước trên cả hai tên miền | 96/96 lượt tải và đo bố cục đạt. 6 lượt menu và 8 lượt hộp xem ảnh PHP chưa xác minh tương tác vì Alpine chưa ở trạng thái sẵn sàng trong profile Edge tạm. |

Ảnh tổng hợp trên máy chạy nằm ở `target/visual-parity/workspace`, `target/migration-qa/home-account`, `target/migration-qa/comparison-auth`, `target/migration-qa/sample-class` và `target/migration-qa/public-domains`. Ảnh của phiên production có thông tin tài khoản và lớp thật nên phần đối chiếu phiên đó dùng các quan sát đã tổng hợp. Đối chiếu từng màn authenticated của PHP theo toàn bộ ma trận viewport còn mở. Xem [bằng chứng công khai các đợt trước](visual-parity.md).

# So sánh giao diện EasyConnect

Microsoft Edge chụp hai hệ thống trong các phiên trình duyệt độc lập, ở trạng thái công khai và cùng kích thước cửa sổ. Phép đo bao phủ 13 đường dẫn trên mỗi hệ thống, tại 360×800, 390×844, 768×1024, 1366×768 và 1920×1080.

## Ảnh màn hình công khai

| Màn hình | 360×800 | 1366×768 |
|---|---|---|
| Trang chủ | [Production](evidence/public-parity/production-home-360x800.jpg) · [Rust](evidence/public-parity/rust-home-360x800.jpg) | [Production](evidence/public-parity/production-home-1366x768.jpg) · [Rust](evidence/public-parity/rust-home-1366x768.jpg) |
| Tính năng | [Production](evidence/public-parity/production-features-360x800.jpg) · [Rust](evidence/public-parity/rust-features-360x800.jpg) | [Production](evidence/public-parity/production-features-1366x768.jpg) · [Rust](evidence/public-parity/rust-features-1366x768.jpg) |
| Không gian học sinh công khai | [Production](evidence/public-parity/production-student-360x800.jpg) · [Rust](evidence/public-parity/rust-student-360x800.jpg) | [Production](evidence/public-parity/production-student-1366x768.jpg) · [Rust](evidence/public-parity/rust-student-1366x768.jpg) |
| Giới thiệu | [Production](evidence/public-parity/production-about-360x800.jpg) · [Rust](evidence/public-parity/rust-about-360x800.jpg) | [Production](evidence/public-parity/production-about-1366x768.jpg) · [Rust](evidence/public-parity/rust-about-1366x768.jpg) |
| Hướng dẫn | [Production](evidence/public-parity/production-guide-360x800.jpg) · [Rust](evidence/public-parity/rust-guide-360x800.jpg) | [Production](evidence/public-parity/production-guide-1366x768.jpg) · [Rust](evidence/public-parity/rust-guide-1366x768.jpg) |
| Hướng dẫn giáo viên | [Production](evidence/public-parity/production-teacherGuide-360x800.jpg) · [Rust](evidence/public-parity/rust-teacherGuide-360x800.jpg) | [Production](evidence/public-parity/production-teacherGuide-1366x768.jpg) · [Rust](evidence/public-parity/rust-teacherGuide-1366x768.jpg) |
| Bảng giá | [Production](evidence/public-parity/production-pricing-360x800.jpg) · [Rust](evidence/public-parity/rust-pricing-360x800.jpg) | [Production](evidence/public-parity/production-pricing-1366x768.jpg) · [Rust](evidence/public-parity/rust-pricing-1366x768.jpg) |
| Hỏi đáp | [Production](evidence/public-parity/production-faq-360x800.jpg) · [Rust](evidence/public-parity/rust-faq-360x800.jpg) | [Production](evidence/public-parity/production-faq-1366x768.jpg) · [Rust](evidence/public-parity/rust-faq-1366x768.jpg) |
| Hỗ trợ | [Production](evidence/public-parity/production-support-360x800.jpg) · [Rust](evidence/public-parity/rust-support-360x800.jpg) | [Production](evidence/public-parity/production-support-1366x768.jpg) · [Rust](evidence/public-parity/rust-support-1366x768.jpg) |
| Đăng nhập | [Production](evidence/public-parity/production-login-360x800.jpg) · [Rust](evidence/public-parity/rust-login-360x800.jpg) | [Production](evidence/public-parity/production-login-1366x768.jpg) · [Rust](evidence/public-parity/rust-login-1366x768.jpg) |
| Đăng ký | [Production](evidence/public-parity/production-register-360x800.jpg) · [Rust](evidence/public-parity/rust-register-360x800.jpg) | [Production](evidence/public-parity/production-register-1366x768.jpg) · [Rust](evidence/public-parity/rust-register-1366x768.jpg) |
| Khôi phục tài khoản | [Production](evidence/public-parity/production-recover-360x800.jpg) · [Rust](evidence/public-parity/rust-recover-360x800.jpg) | [Production](evidence/public-parity/production-recover-1366x768.jpg) · [Rust](evidence/public-parity/rust-recover-1366x768.jpg) |
| Điểm vào PWA | [Production](evidence/public-parity/production-app-360x800.jpg) · [Rust](evidence/public-parity/rust-app-360x800.jpg) | [Production](evidence/public-parity/production-app-1366x768.jpg) · [Rust](evidence/public-parity/rust-app-1366x768.jpg) |

Trang chủ tại các kích thước còn lại

| Viewport | Production | Rust |
|---|---|---|
| 390×844 | [Ảnh](evidence/public-parity/production-home-390x844.jpg) | [Ảnh](evidence/public-parity/rust-home-390x844.jpg) |
| 768×1024 | [Ảnh](evidence/public-parity/production-home-768x1024.jpg) | [Ảnh](evidence/public-parity/rust-home-768x1024.jpg) |
| 1920×1080 | [Ảnh](evidence/public-parity/production-home-1920x1080.jpg) | [Ảnh](evidence/public-parity/rust-home-1920x1080.jpg) |

## Sai khác quan sát

- Trang chủ Production có hero mở rộng, nhóm minh họa quy trình học tập và các tình huống khảo thí. Rust dùng hero giới hạn chiều rộng, một lưới tính năng và bố cục nội dung ngắn hơn. Menu Rust đã thêm đích Trang chủ, Dành cho học sinh và Cài trên điện thoại trong menu mobile. Vị trí hành động chính, mật độ, kiểu chữ và nội dung còn khác.
- Đăng nhập trên Production có biểu trưng bên ngoài thẻ, lựa chọn ghi nhớ, nút Google, hướng dẫn cài và liên kết hỗ trợ/pháp lý. Rust đặt biểu trưng trong thẻ và có luồng username/email, Google và khôi phục. Đăng ký Production có trường xác nhận mật khẩu. Rust còn thiếu nhóm liên kết và xác nhận tương ứng.
- Production và Rust đều đưa khách mở `/app` tới đăng nhập sau bản sửa. Cả hai route dùng ảnh màn hình cuối sau chuyển hướng. Kiểm thử riêng xác minh lại đường đi khi service worker Rust đã điều khiển trang.
- Hướng dẫn, bảng giá, hỏi đáp và hỗ trợ có bố cục, tiêu đề hoặc nhóm nội dung khác. Đã xác minh trạng thái đầu tiên và kích thước công khai. Phiên giáo viên sau đó được kiểm tra ở chế độ đọc. Trạng thái lỗi, mạng chậm và các luồng học sinh Production còn chờ xác minh.

## Phiên giáo viên Production

| Màn hình | Đã quan sát trực tiếp |
|---|---|
| Dashboard | Thao tác nhanh, lớp của tôi, lịch dạy, bài kiểm tra gần đây và nhật ký. |
| Lớp học | Chỉ tiêu, bộ lọc lớp hoạt động/lưu trữ, lớp quản lý/được chia sẻ/tham gia dạy. Form tạo lớp có workspace sở hữu, tên, môn, khối, chính sách vào lớp và mô tả. |
| Chi tiết lớp | Lối cập nhật lớp và chia sẻ, Bảng tin, Lộ trình, Bài giảng, Tài liệu, Bài tập, Kiểm tra, Thành viên, Bảng điểm và Nhận xét. |
| Kho học liệu | Nhóm bài giảng, giáo án, tài liệu. Tìm, lọc môn/khối/thời gian, sắp xếp, xem và xuất bản. |
| Bài tập và chấm bài | Danh mục bài tập, giao cho lớp và trạng thái đã giao. Biểu mẫu giao bài có lớp, hạn nộp, nộp muộn và nộp lại. |
| Ngân hàng câu hỏi | Thêm câu/nhóm, dán hàng loạt, Excel, JSON, sửa, nhân bản, lọc loại và độ khó. |
| Nhập đề | Word/Excel, mẫu nhận diện, phân tích, bản nháp, đổi tên, tìm/lọc và tiếp tục chỉnh sửa. |
| Đề thi và kết quả | Tạo, giao, xem chi tiết, sao chép, sửa, xoá, bù giờ và gỡ. |
| Gói dịch vụ | Quota theo gói, trạng thái gói, lựa chọn gia hạn và nâng cấp. |
| Cài đặt | Kết nối, hồ sơ, tên miền và thương hiệu. Có hành động đồng bộ Drive và ngắt kết nối. |

Đã cập nhật Rust để mở đủ mục điều hướng không gian giáo viên trên mobile, tách Bài giảng/Tài liệu và thêm Bảng điểm lớp. Đã xây dựng màn hình giao bài, chấm bài nộp dạng văn bản và xem lại bài kiểm tra theo quyền công bố. Bảng trên ghi chức năng quan sát được, ảnh kèm trong báo cáo chỉ dùng giao diện công khai.

Nguồn công khai [EasyConnect Production](https://connect.easycheck.io.vn/) và [Đăng nhập Production](https://connect.easycheck.io.vn/login).

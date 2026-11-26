# Bằng chứng giao diện

Dùng Edge tại 360×800, 390×844, 430×932, 768×1024, 1366×768 và 1920×1080. Hai hệ thống dùng cùng kích thước cửa sổ và tỷ lệ pixel. Chụp với cache và service worker tắt, cho tải Plus Jakarta Sans trên cả hai hệ thống.

- **432 ca render Pass, 0 Fail** cho 36 URL công khai ở sáu viewport trên hai hệ thống. Kiểm tra HTTP, phần tử chính, tràn ngang và lỗi JavaScript. Đây là số ca tải và hiển thị, mỗi ca không đánh giá mọi pixel hay hành vi.
- **107 trạng thái tham chiếu Blocked** do fixture Blade khách không khởi tạo Alpine. Gồm 5 ca thao tác menu trên trang chủ, 6 ca hộp xem poster ở trang cài đặt và 96 ca hộp phóng to trong 16 bài hướng dẫn. Bản Vue đã thực thi kiểm thử menu, FAQ, hộp phóng to và chọn thiết bị bằng các kịch bản tương ứng.
- Các ảnh `laravel-*-normalized-*.png` ẩn drawer hoặc lớp phủ chưa khởi tạo để so bố cục cùng trạng thái. Ảnh `laravel-*.png` lưu trang nguyên trạng. Các lượt Blocked không được tính là kiểm thử tương tác Pass.
- **60 ca render có phiên Pass** gồm 30 ca Rust và 30 ca Laravel cho dashboard giáo viên/học sinh, danh sách và chi tiết lớp giáo viên, danh sách bài tập học sinh. Hai bộ dùng dữ liệu tổng hợp riêng, vì vậy chỉ đối chiếu bố cục và điều hướng. Kịch bản Rust kiểm thêm thu gọn sidebar, hộp tạo lớp, menu chuyên mục di động và lưu tên lớp. [Báo cáo test](test-report.md).

## Ảnh mẫu

Laravel ở bên trái, Rust ở bên phải. Toàn bộ ảnh thô nằm dưới `target/visual-parity/` trên máy chạy. [Kết quả JSON công khai](../evidence/migration-parity/public-results.json).

| Màn hình | Viewport | Ảnh |
|---|---:|---|
| Trang chủ, drawer Laravel ẩn để so bố cục | 360 | [Ảnh đôi](../evidence/migration-parity/home-360.jpg) |
| Đăng nhập, khác hàng ghi nhớ phiên | 390 | [Ảnh đôi](../evidence/migration-parity/login-390.jpg) |
| Tính năng | 1920 | [Ảnh đôi](../evidence/migration-parity/tinh-nang-1920.jpg) |
| Bảng giá | 1366 | [Ảnh đôi](../evidence/migration-parity/pricing-1366.jpg) |
| Hướng dẫn cài, lớp phủ Laravel ẩn để so bố cục | 390 | [Ảnh đôi](../evidence/migration-parity/huong-dan-cai-dat-390.jpg) |
| Bài nhập đề, lớp phủ Laravel ẩn để so bố cục | 1366 | [Ảnh đôi](../evidence/migration-parity/huong-dan-giao-vien-import-bo-de-1366.jpg) |
| Dashboard giáo viên | 1366 | [Ảnh đôi](../evidence/migration-parity/teacher-dashboard-1366.jpg) |
| Danh sách lớp giáo viên | 390 | [Ảnh đôi](../evidence/migration-parity/teacher-classes-390.jpg) |
| Chi tiết lớp giáo viên | 390, 1366 | [Ảnh mobile](../evidence/migration-parity/teacher-class-detail-390.jpg), [ảnh desktop](../evidence/migration-parity/teacher-class-detail-1366.jpg) |
| Dashboard học sinh | 390 | [Ảnh đôi](../evidence/migration-parity/student-dashboard-390.jpg) |
| Danh sách bài tập học sinh | 768 | [Ảnh đôi](../evidence/migration-parity/student-assignments-768.jpg) |

## Sai khác

| Phân loại | Ghi nhận |
|---|---|
| Khác biệt kỹ thuật có lý do | Điểm vào và API dùng route Rust. UI EasyCheck bị loại theo quy tắc chuyển đổi. Device guide Vue nhận diện user-agent thật trong lần duyệt. QR dùng tài nguyên tĩnh. |
| Khác biệt cần chỉnh sửa | Ghi nhớ phiên, menu trang chủ có tài khoản, thương hiệu tenant, UI quản trị và các khối chưa đủ dữ liệu trên dashboard. |
| Chưa thể xác nhận | Các trạng thái tham chiếu Alpine, OAuth, email, Drive, thanh toán, thiết bị thật và các màn hình còn lại theo vai trò. |

Chạy `node tests/visual/legacy-fixture.mjs` để dựng SQLite tổng hợp và chụp hai bản công khai cục bộ. Với màn hình có phiên, chạy `node tests/e2e/workspace-ui.mjs` cho Rust và bật `EC_VISUAL_SCOPE=workspace` khi chạy `node tests/visual/legacy-fixture.mjs` cho Laravel. Dùng `EC_VISUAL_RUST` và `EC_VISUAL_LEGACY` cho cổng tùy chọn, `PHP_BINARY` và `BROWSER_BINARY` khi máy cài tại đường dẫn khác.

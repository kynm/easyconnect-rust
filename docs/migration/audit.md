# Audit chuyển đổi EasyConnect

Ngày 26/11/2026. Nguồn cũ là `D:/laragon/www/easyconnect`, nhánh `develop`, commit `e52d808`. Working tree cũ có tài liệu audit đang làm. Nguồn mới là `D:/laragon/www/easyconnect-rust`, nhánh `develop`, baseline `1c799eb`. Audit không ghi vào checkout cũ. CodeGraph cũ chỉ có cấu hình và thiếu chỉ mục sử dụng được. Bản Rust chưa có thư mục chỉ mục. Dùng route list của Artisan và đọc mã nguồn.

| Bề mặt | Laravel | Rust |
|---|---|---|
| Kiến trúc | PHP 8.3, Laravel 13, Eloquent, Livewire 4, Blade, Tailwind và Vite | Axum, Tokio, SQLx/MySQL, Vue 3, Pinia, Vue Router, Tailwind và Vite |
| Mã nguồn | `routes/`, `app/Domain/`, `app/Http/`, `app/Livewire/`, `resources/views/` | `backend/src/modules/`, `backend/src/integrations/`, `frontend/src/views/`, `frontend/src/components/` |
| Kho dữ liệu | MySQL và tệp trên ổ đĩa hoặc Google Drive | Schema nghiệp vụ Laravel, session/hàng công việc riêng và storage adapters |
| UI | 128 tệp Blade, logo/ảnh trong `public`, Plus Jakarta Sans; CSS trang chủ và footer dạng tĩnh | 33 Vue views, 56 route Vue, ảnh trong `frontend/public`, CSS Tailwind |
| Phân quyền | Guest, student, teacher, chủ/đồng quản lý lớp, admin và các vai trò quản trị chuyên biệt | Rust guards và session theo workspace. [Ma trận quyền](permissions-parity.md) |
| Route | 258 mục đăng ký | [Bản đồ từng mục](route-mapping.md) |
| Tài nguyên tái sử dụng | Ảnh, logo, đường dẫn biểu tượng, CSS marketing và HTML trình bày | Chuyển binding Blade/Livewire/Alpine sang Vue; API và guard lấy từ Axum |

P0 gồm mất đường dẫn lõi, dữ liệu, quyền, hợp đồng API hoặc hành trình tài khoản. P1 gồm bố cục và thao tác thiếu, điều hướng, trạng thái và responsive. P2 gồm sai khác nhỏ về typography, màu và khoảng cách. Xem [ma trận chức năng](feature-parity.md) và [sổ vấn đề](unresolved-issues.md).

## Tác động lát trang chủ

Đối chiếu `PublicPageController::home`, `pages/home.blade.php`, biểu tượng, footer, CSS tham chiếu và route `/` của Vue. Chuyển bố cục và tương tác marketing sang Vue. Dùng hành trình đăng nhập và endpoint OAuth hiện có. Phạm vi lát này là giao diện công khai, không sửa handler Rust, SQL, dữ liệu hoặc kiểm soát phiên. Hoàn tác bằng bỏ commit UI. Kiểm tra sáu viewport, menu, CTA, liên kết nội bộ, FAQ, console và ảnh. Trạng thái tenant tùy biến, HTML/Markdown và tài khoản đăng nhập cần xác minh riêng.

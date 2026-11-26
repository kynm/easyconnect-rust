# Báo cáo đồng bộ Rust

Ngày 26/11/2026, nhánh `codex/production-parity` từ commit `32873f5`. Backend thực tế là Axum, Tokio và SQLx MySQL. Frontend thực tế là Vue 3, TypeScript, Vite và Workbox. Bản build frontend được Axum phục vụ cùng origin tại `127.0.0.1:18091`.

| Phân hệ | Thay đổi | Ảnh hưởng và xác minh |
|---|---|---|
| Khảo thí | `backend/src/modules/examinations/extra.rs` đọc thêm trạng thái bài giao cũ `ACTIVE`. | Điều kiện thành viên, lớp hoạt động và cấu trúc DTO hiện hành tiếp tục áp dụng. Test MySQL dùng ba trạng thái trên bản ghi tổng hợp. |
| PWA | `backend/src/modules/tenants/mod.rs` đặt manifest trỏ `/app`, giữ định danh cài đặt `/`. `frontend/vite.config.ts` để trình duyệt chuyển hướng qua server kể cả khi Workbox đã kiểm soát trang và chuyển tiếp `/app` ở Vite. | Đổi hành vi mở ứng dụng theo phiên. Có kiểm thử hồi quy manifest và kịch bản mở lại trong Edge. Vite dùng `EASYCONNECT_DEV_BACKEND=http://127.0.0.1:18091` để nối phiên staging này. |
| Điều hướng | `frontend/src/components/PublicShell.vue` bổ sung Trang chủ, Dành cho học sinh, Cài đặt trên điện thoại và trạng thái mở của menu mobile. | Dùng route sẵn có. Ảnh cùng viewport và kịch bản click xác minh lối vào. |
| Bài tập | `backend/src/modules/assignments/mod.rs` sắp xếp bài theo lần phát hành mới nhất học sinh có quyền thấy. | Khắc phục lỗi MySQL 3065 gây HTTP 500. Giữ DTO, điều kiện hiện có và đúng một hàng mỗi bài. |
| Kiểm thử | `backend/tests/integration_staging.rs` bổ sung xác nhận danh sách và manifest. `scripts/e2e-parity-smoke.mjs` dùng tài khoản tổng hợp trên localhost. | Tài khoản và lớp tổng hợp phát sinh trong MySQL staging. |

`.env` của workspace chỉ tới schema `easyconnect`. Phiên chạy này đặt đích database riêng là `easyconnect_rust_staging` và dùng cổng 18091 để tránh tiến trình đang nghe 8091. MySQL 8.0.46 xác nhận hai migration SQLx sẵn có thành công. Phần đồng bộ này không yêu cầu migration mới.

G1 rà soát các caller danh sách lớp, PWA, danh sách bài tập và điều hướng. G2 theo kết quả kiểm thử cục bộ. G3 còn các luồng Production sau đăng nhập và sandbox. G4 chưa thực hiện. CodeGraph không có index trong workspace Rust, nên truy vết dùng mã nguồn, Git, audit PHP và test. Hoàn tác bằng việc revert các thay đổi tương ứng trên nhánh và build lại frontend/backend.

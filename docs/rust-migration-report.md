# Báo cáo đồng bộ Rust

Ngày 26/11/2026, nhánh `codex/production-parity` từ commit `32873f5`. Backend thực tế là Axum, Tokio và SQLx MySQL. Frontend thực tế là Vue 3, TypeScript, Vite và Workbox. Bản build frontend được Axum phục vụ cùng origin tại `127.0.0.1:18091`.

| Phân hệ | Thay đổi | Ảnh hưởng và xác minh |
|---|---|---|
| Khảo thí | `backend/src/modules/examinations/extra.rs` đọc thêm trạng thái bài giao cũ `ACTIVE`. | Điều kiện thành viên, lớp hoạt động và cấu trúc DTO hiện hành tiếp tục áp dụng. Test MySQL dùng ba trạng thái trên bản ghi tổng hợp. |
| PWA | `backend/src/modules/tenants/mod.rs` đặt manifest trỏ `/app`, giữ định danh cài đặt `/`. `frontend/vite.config.ts` để trình duyệt chuyển hướng qua server kể cả khi Workbox đã kiểm soát trang và chuyển tiếp `/app` ở Vite. | Đổi hành vi mở ứng dụng theo phiên. Có kiểm thử hồi quy manifest và kịch bản mở lại trong Edge. Vite dùng `EASYCONNECT_DEV_BACKEND=http://127.0.0.1:18091` để nối phiên staging này. |
| Điều hướng | `frontend/src/components/PublicShell.vue` bổ sung Trang chủ, Dành cho học sinh, Cài đặt trên điện thoại và trạng thái mở của menu mobile. | Dùng route sẵn có. Ảnh cùng viewport và kịch bản click xác minh lối vào. |
| Bài tập | `backend/src/modules/assignments/mod.rs` sắp xếp bài theo lần phát hành mới nhất học sinh có quyền thấy. | Khắc phục lỗi MySQL 3065 gây HTTP 500. Giữ DTO, điều kiện hiện có và đúng một hàng mỗi bài. |
| Kiểm thử | `backend/tests/integration_staging.rs` bổ sung xác nhận danh sách và manifest. `scripts/e2e-parity-smoke.mjs` dùng tài khoản tổng hợp trên localhost. | Tài khoản và lớp tổng hợp phát sinh trong MySQL staging. |

## Cập nhật sau khi có phiên giáo viên

- Dùng `class_members` và `class_join_requests` theo cấu trúc PHP để liệt kê, duyệt và từ chối yêu cầu. Duyệt lời mời kiểm tra lại sĩ số. Form tạo lớp dùng `REQUIRE_APPROVAL`, tên trạng thái mà schema và API đang hiểu.
- Giao bài, lọc theo lớp/học sinh, nộp văn bản và chấm qua các bảng `assignments`, `assignment_publications`, `assignment_publication_students` và `submissions`. Cập nhật lần giao chạy trong giao dịch và dùng khóa hiện hữu `(assignment_id, class_id)`.
- Xem lại bài thi và phân tích giáo viên đọc cột `content` và `earned_score` của snapshot PHP. Chính sách công bố được dùng chung giữa nộp bài, xem lại và lịch sử. Route điểm trả `null` khi kết quả chưa công bố. Trang xem lại Vue đọc cùng API.
- Tiếp tục lượt thi đọc `started_at` và `expires_at` dưới dạng `TIMESTAMP` có múi giờ. API giữ định dạng chuỗi cũ và trả lại đáp án đã lưu cùng thời hạn của lượt hiện tại.
- Khung giáo viên trên điện thoại truy cập được toàn bộ mục chức năng. Chi tiết lớp dùng tab Bài giảng, Tài liệu và bảng điểm phân trang dựa trên API sẵn có.

`.env` của workspace chỉ tới schema `easyconnect`. Phiên thử tiếp tục dùng schema `easyconnect_rust_staging` có sẵn và cổng 18091 để tránh tiến trình đang nghe 8091. MySQL 8.0.46 xác nhận hai migration SQLx sẵn có thành công. Cập nhật này giữ nguyên cả các file migration lẫn schema.

Đối chiếu chỉ đọc `information_schema` kiểm tra 11 bảng và 145 cột trên mỗi schema `easyconnect` và `easyconnect_rust_staging`. Không có cột thiếu hoặc khác kiểu/nullable từ staging sang schema đang dùng.

G1 rà soát caller lớp, bài tập, khảo thí và điều hướng. G2 theo kết quả kiểm thử cục bộ. G3 còn các luồng Production theo vai trò học sinh/quản trị và sandbox. G4 chưa thực hiện. CodeGraph không có index trong workspace Rust, nên truy vết dùng mã nguồn, Git, audit PHP và test. Hoàn tác bằng việc revert các thay đổi tương ứng trên nhánh và build lại frontend/backend.

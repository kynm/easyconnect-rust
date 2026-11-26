# EasyConnect Rust — Production Readiness Assessment

> **Assessment Date:** 2026-11-26  
> **Verdict:** **NOT READY** (cho việc thay thế hoàn toàn hệ thống PHP EasyConnect trên production tại thời điểm hiện tại)

---

## 1. Kết luận tổng thể: `NOT READY`

Nền tảng lõi **Rust (Axum + SQLx) + Vue 3** đã chứng minh độ ổn định kỹ thuật cao (biên dịch sạch không cảnh báo, 13/13 automated tests PASS, bộ nhớ thấp ~24 MB Working Set, phản hồi API ~13.5 ms, không có lỗi 5xx, tương thích UTF-8 và bảo toàn schema MySQL cũ, loại bỏ hoàn toàn EasyCheck).

Tuy nhiên, hệ thống **chưa đủ điều kiện triển khai production thay thế hệ thống cũ** vì vẫn còn **1 blocker mức P0 về độ phủ chức năng** và **2 hạng mục bảo mật mức P1** cùng điều kiện vận hành production chưa hoàn tất.

---

## 2. Đánh giá theo từng tiêu chí Production

| Tiêu chí | Trạng thái | Ghi chú thực tế |
|---|---|---|
| Release build thành công (`cargo build --release`, `vite build`) | **PASS** | `easyconnect-server.exe` + `frontend/dist` build sạch |
| Single-origin phục vụ SPA + API trên `:8091` | **PASS** | Đã sửa `BUG-001`, giữ `404` cho `/api/*` và route EasyCheck |
| Database kết nối ổn định, không mất dữ liệu | **PASS** | `easyconnect_rust_staging` 87 bảng, migration additive an toàn |
| Health check & Prometheus metrics | **PASS** | `/health/live`, `/health/ready`, `/metrics` hoạt động, `0` lỗi 5xx |
| Rate limiting đăng nhập & bảo vệ IDOR/SQLi | **PASS** | `429` sau 5 lần/IP/10 phút; IDOR roster `403`; SQLx parameterized |
| Mobile & Desktop responsive (các màn hình hiện có) | **PASS** | Đã sửa lỗi đè chữ header mobile (`BUG-012`), 0 console errors |
| **Độ phủ chức năng cốt lõi so với hệ thống cũ (`GAP-001`)** | **FAIL (P0)** | Mới có 5 view Vue 3 & 30 API; thiếu UI/CRUD Chi tiết lớp, Quản lý học sinh, Tạo/Sửa/Import đề thi, Chấm bài tập, Bảng điểm, Quản trị |
| **CSRF validation middleware (`BUG-006`)** | **FAIL (P1)** | Chưa xác thực `X-CSRF-Token` trên mutation endpoints |
| **CORS allowlist cho custom tenant domains (`BUG-007`)** | **FAIL (P1)** | Chưa cấu hình `CorsLayer` theo `tenant_domains` |
| Cấu hình production, secrets & HTTPS (`SESSION_COOKIE_SECURE=true`) | **BLOCKED** | Môi trường hiện tại đang chạy `.env` dev; cần secret production (`SESSION_SECRET`, `TOKEN_ENCRYPTION_KEY`, `LEGACY_LARAVEL_APP_KEY`, Google OAuth/Drive) |
| Dịch vụ tự khởi động lại (WinSW) & Apache reverse proxy | **BLOCKED** | Đã có script `deploy/windows/*` và `deploy/apache/easyconnect-rust.conf`, chưa áp dụng do yêu cầu phê duyệt G2 |
| Phương án Backup & Rollback | **PASS (Docs/Scripts)** | Có sẵn `docs/migration/ROLLBACK_PLAN.md`, `deploy/windows/backup.ps1`, `rollback.ps1` |

---

## 3. Điều kiện bắt buộc để chuyển sang `READY`

1. **Hoàn thiện Feature Parity (`GAP-001`)**: Triển khai đầy đủ các màn hình và API còn thiếu theo `FEATURE_INVENTORY.md` (Chi tiết lớp & quản lý học sinh, Tạo/Sửa/Import bộ đề kiểm tra, Giao & chấm bài tập, Bảng điểm, Quản trị hệ thống, luồng callback Google OAuth & Google Drive).
2. **Đóng 2 lỗ hổng bảo mật P1**:
   - Bổ sung middleware kiểm tra `X-CSRF-Token` đối chiếu `ec_sessions.csrf_token` cho các request `POST`/`PUT`/`PATCH`/`DELETE` xác thực bằng cookie (`BUG-006`).
   - Bổ sung `CorsLayer` chỉ cho phép `https://connect.easycheck.io.vn` và các `tenant_domains` đang `ACTIVE` (`BUG-007`).
3. **Kiểm thử E2E đầy đủ trên staging với toàn bộ vai trò**: Bao gồm tài khoản Admin (`SUPER_ADMIN`, `FINANCE_ADMIN`, `SUPPORT_ADMIN`, `VIEWER`), giáo viên tạo & giao đề, học sinh làm & nộp bài end-to-end, và xác thực Google OAuth/Drive thật.
4. **Chuẩn bị cắt chuyển production (cần phê duyệt G2)**: Thiết lập `.env` production (`APP_ENV=production`, `SESSION_COOKIE_SECURE=true`, keys thật), backup DB bằng `deploy/windows/backup.ps1`, cài đặt WinSW service và smoke test sau cutover.

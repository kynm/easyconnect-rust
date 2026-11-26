# EasyConnect Rust — Functional & Technical Test Checklist

> **Test Date:** 2026-11-26  
> **Quy ước:** `PASS` (đã chạy thực tế & xác minh), `FAIL` (chạy thực tế có lỗi), `BLOCKED` (chặn do thiếu tài khoản/secret/chưa triển khai), `NOT TESTED` (chưa thực hiện).

## 1. Build & Compilation

| Hạng mục | Kết quả | Bằng chứng |
|---|---|---|
| `cargo fmt --all -- --check` | **PASS** | Exit 0 |
| `cargo clippy --workspace --all-targets --locked -- -D warnings` | **PASS** | Exit 0, 0 warnings |
| `cargo test --workspace --locked` | **PASS** | 10 unit + 3 MySQL integration passed |
| `cargo build --release` | **PASS** | `target/release/easyconnect-server.exe` |
| `npm run typecheck` (`vue-tsc --noEmit`) | **PASS** | Exit 0 |
| `npm run build` (`vite build` + PWA) | **PASS** | `frontend/dist` + `sw.js` |

## 2. Startup, Health, SPA & Database

| Hạng mục | Kết quả | Bằng chứng |
|---|---|---|
| Khởi chạy Rust Backend (`127.0.0.1:8091`) | **PASS** | Log JSON, bind thành công < 1s |
| Khởi chạy Vite Frontend (`127.0.0.1:5173`) | **PASS** | Ready trong 648ms |
| `GET /health/live`, `/up`, `/health/ready` | **PASS** | HTTP 200, MySQL ping OK |
| `GET /metrics` (Prometheus + `noindex`) | **PASS** | HTTP 200, header `x-robots-tag: noindex, nofollow, noarchive` |
| `GET /api/docs` & `/api/openapi.json` | **PASS** | HTTP 200, Swagger UI hiển thị trên trình duyệt |
| `GET /manifest.webmanifest` | **PASS** | HTTP 200, `start_url: "/"` (sau sửa `BUG-010`) |
| Single-origin SPA serving trên `:8091` (`/`, `/login`, `/register`, `/student/dashboard`, F5) | **PASS** | HTTP 200 trên trình duyệt sau sửa `BUG-001` |
| Kiểm tra schema MySQL (`utf8mb4_unicode_ci`, 87 bảng, 2 migrations) | **PASS** | Không mất dữ liệu, tiếng Việt UTF-8 hiển thị chuẩn |

## 3. Loại bỏ EasyCheck (Bắt buộc theo `AGENTS.md`)

| Hạng mục | Kết quả | Bằng chứng |
|---|---|---|
| Chặn `/api/v1/attendance`, `/auth/google/link`, `/portal/connect.html`, `/diem-danh`, `/hoc-phi`, `/phu-huynh`, `/easyconnect-va-easycheck` | **PASS** | Trả HTTP 404 (kể cả khi bật SPA fallback) |
| Hợp đồng EasyCheck cũ `api.easycheck.io.vn/api/v1/easyconnect` | **BLOCKED (By Design)** | Đã loại bỏ hoàn toàn theo `EASYCHECK_INTEGRATION_REMOVAL.md` & `AGENTS.md` |

## 4. Chức năng theo Nhóm người dùng

### 4.1. Giáo viên (`TEACHER`)
| Chức năng | Kết quả | Bằng chứng / Ghi chú |
|---|---|---|
| Đăng ký tài khoản + cấp mã khôi phục 192-bit + gói `FREE` | **PASS** | Trình duyệt & API |
| Đăng nhập, đăng xuất, F5 giữ phiên | **PASS** | Trình duyệt & API |
| Xem trang chủ giáo viên (`/teacher/dashboard`) | **PASS** | Trình duyệt (Desktop & Mobile) |
| API Tạo lớp (`AUTO_APPROVE`, `OPEN`), xem danh sách lớp, xem thành viên | **PASS** | Live API + regression test |
| API Ngân hàng câu hỏi (`GET/POST /question-banks`, `GET/POST/DELETE /questions`) | **PASS** | Live API |
| API Bài tập (`GET/POST/DELETE /assignments`) | **PASS** | Live API |
| API Bài giảng & Bảng tin lớp (`GET/POST /lessons`, `GET/POST /classes/{id}/feed`) | **PASS** | Live API |
| API Gói dịch vụ & Trạng thái Google Drive (`GET /subscription`, `GET /google-drive/status`) | **PASS** | Live API |
| UI Chi tiết lớp, Quản lý học sinh, Tạo/Sửa/Import đề thi, Chấm bài | **BLOCKED** | Chưa có view Vue 3 & endpoint CRUD tương ứng (`GAP-001`) |

### 4.2. Học sinh (`STUDENT`)
| Chức năng | Kết quả | Bằng chứng / Ghi chú |
|---|---|---|
| Đăng ký, đăng nhập, đăng xuất, F5 giữ phiên | **PASS** | Trình duyệt & API |
| Xem trang chủ học sinh (`/student/dashboard`) | **PASS** | Trình duyệt (Desktop & Mobile) |
| Tham gia lớp bằng mã (`AUTO_APPROVE` & legacy `OPEN` `IELTS11`) | **PASS** | Live API → `ACTIVE` (sau sửa `BUG-002`) |
| Chặn học sinh xem danh sách thành viên lớp (IDOR) | **PASS** | HTTP 403 |
| Chặn học sinh gọi API giáo viên/admin | **PASS** | HTTP 403 |
| Làm bài & nộp bài kiểm tra (UI + API + Golden Master grading) | **PASS (Partial)** | Golden Master unit tests PASS; `ACTIVE` status & resume `IN_PROGRESS` đã sửa; cần test thêm E2E có đề thi đầy đủ trên UI |
| Thông tin cá nhân, Xem điểm, Lộ trình học trên UI | **BLOCKED** | Chưa có view Vue 3 tương ứng (`GAP-001`) |

### 4.3. Quản trị (`SUPER_ADMIN`, `FINANCE_ADMIN`, `SUPPORT_ADMIN`, `VIEWER`)
| Chức năng | Kết quả | Bằng chứng / Ghi chú |
|---|---|---|
| Chặn non-admin truy cập `/api/v1/admin/*` | **PASS** | Trả `401` (ẩn danh) và `403` (teacher/student) |
| Đăng nhập tài khoản Admin seeded & thao tác UI quản trị | **BLOCKED** | Không có mật khẩu plaintext của user seeded & chưa có Admin UI (`GAP-001`) |

## 5. Bảo mật & Responsive

| Hạng mục | Kết quả | Bằng chứng / Ghi chú |
|---|---|---|
| SQL Injection probe trên `/api/v1/auth/login` | **PASS** | Trả `422` an toàn |
| Rate limiting `/api/v1/auth/login` (5 lần/IP/10 phút) | **PASS** | Lần thứ 6 trả `429 Too Many Requests` (sau sửa `BUG-005`) |
| Cookie `HttpOnly; SameSite=Lax`, host-only | **PASS** | Xác minh từ `Set-Cookie` header |
| CSRF validation middleware (`X-CSRF-Token`) | **FAIL (Open)** | Chưa có middleware xác thực CSRF (`BUG-006`) |
| CORS allowlist cho custom tenant domains | **FAIL (Open)** | Chưa gắn `CorsLayer` (`BUG-007`) |
| Responsive Desktop `1280×800` & Mobile `360×800`, `390×844`, `768×1024` | **PASS** | 0 tràn ngang, header hết đè chữ, touch target ≥ `44px` (sau sửa `BUG-012`) |
| Tích hợp ngoài Google OAuth / Google Drive / Cloudflare SaaS | **BLOCKED** | Thiếu OAuth/API credentials trong môi trường local |

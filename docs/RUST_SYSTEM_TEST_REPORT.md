# EasyConnect Rust — Comprehensive System Test Report

> **Test Date:** 2026-11-26  
> **Repository:** `d:\laragon\www\easyconnect-rust`  
> **Environment:** Windows 11 (Laragon), MySQL (`easyconnect_rust_staging`, `utf8mb4_unicode_ci`), Rust Stable (Edition 2024), Node.js / Vite 6, Live Browser (Chromium via Playwright/Webview)  
> **Governance Reference:** `AGENTS.md`, `d:\laragon\www\easyconnect\docs\audit\*`

---

## 1. Kiến trúc thực tế sau chuyển đổi

Hệ thống `easyconnect-rust` được triển khai theo mô hình **Modular Monolith độc lập hoàn toàn với PHP và EasyCheck**:

- **Backend (`backend/`, crate `easyconnect-server`)**:
  - Framework: **Axum 0.8**, **Tokio**, **SQLx 0.8 (MySQL)**, **Tower / Tower-HTTP 0.6**, **Utoipa 5 + Swagger UI**, **Tracing JSON**.
  - Bảo mật mật khẩu & mã hóa: **Argon2id** + tương thích xác thực ngược **PHP Bcrypt `$2y$`** (tự động rehash khi đăng nhập), **AES-256-GCM** + giải mã chỉ đọc **Laravel `Crypt`**.
  - Cơ chế phiên: Cookie server-side `ec_sessions` (host-only, `HttpOnly`, `SameSite=Lax`, `Secure` theo `SESSION_COOKIE_SECURE`), fallback Bearer token tương thích Sanctum (`personal_access_tokens`).
  - Background worker: `spawn_quiz_expiry_worker` (Tokio interval 60s + MySQL `GET_LOCK` + `FOR UPDATE` tự động chấm & đóng lượt thi quá hạn).
  - Các module hiện có: `auth`, `classrooms`, `question_bank`, `examinations`, `assignments`, `resources`, `billing`, `notifications`, `tenants`, `administration`, `integrations/google_auth`, `integrations/google_drive`.
  - **Zero EasyCheck Integration**: Không port `api.easycheck.io.vn`, `student_connection_codes`, `/api/v1/attendance`, `/auth/google/link`, `/portal/*`, `/diem-danh`, `/hoc-phi`, `/phu-huynh`, `/easyconnect-va-easycheck`, không dùng cookie `.easycheck.io.vn`.
- **Frontend (`frontend/`)**:
  - Framework: **Vue 3.5**, **TypeScript 5.7**, **Vite 6**, **Vue Router 4**, **Pinia 3**, **Tailwind CSS 3.4**, **PWA (`vite-plugin-pwa`)**.
  - Số view hiện có: **5 views** (`HomeView`, `LoginView`, `RegisterView`, `DashboardView`, `QuizPlayerView`) trên 6 route.
  - Phục vụ SPA: Sau khi sửa `BUG-001`, Rust server phục vụ trực tiếp `frontend/dist` + SPA fallback (`index.html`, HTTP 200) trên `127.0.0.1:8091` đồng thời giữ cứng HTTP 404 cho các route EasyCheck đã loại bỏ và `/api/*` không tồn tại.
- **Database**:
  - `easyconnect_rust_staging` (MySQL, `utf8mb4` / `utf8mb4_unicode_ci`), **87 bảng** (bảo toàn bảng lõi từ hệ thống cũ + bảng mới `ec_sessions`, `ec_background_jobs`, `_sqlx_migrations`).

---

## 2. Danh sách service đã khởi chạy & Môi trường

| Service | Địa chỉ / Cổng | Trạng thái | Ghi chú |
|---|---|---|---|
| MySQL Server (Laragon) | `127.0.0.1:3306` | **RUNNING** | Database `easyconnect_rust_staging`, 87 bảng |
| Rust Backend (`easyconnect-server.exe` release) | `http://127.0.0.1:8091` | **RUNNING** | Health `/health/live`, `/health/ready`, `/metrics`, `/api/docs`, SPA `/` |
| Vite Dev Server (`frontend/`) | `http://127.0.0.1:5173` | **RUNNING** | Proxy `/api`, `/manifest.webmanifest`, `/health` → `:8091` |
| Apache / WinSW Production | — | **NOT MUTATED** | Không tác động production theo quy tắc G2 |

---

## 3. Trạng thái Build & Automated Tests

| Kiểm tra | Lệnh | Kết quả |
|---|---|---|
| Format check | `cargo fmt --all -- --check` | **PASS (exit 0)** |
| Clippy lint | `cargo clippy --workspace --all-targets --locked -- -D warnings` | **PASS (exit 0, 0 warnings)** |
| Unit & Integration tests | `cargo test --workspace --locked` | **PASS (10 unit + 3 MySQL integration = 13 passed, 0 failed)** |
| Release binary build | `cargo build --release` | **PASS (`target/release/easyconnect-server.exe`)** |
| Frontend TypeScript check | `npm run typecheck` (`vue-tsc --noEmit`) | **PASS (exit 0)** |
| Frontend Production build | `npm run build` (`vite build` + PWA `sw.js`) | **PASS (exit 0, 117.28 kB JS / 44.18 kB gzip)** |

---

## 4. Kết quả kiểm tra Cơ sở dữ liệu

- **Charset & Collation**: `utf8mb4` / `utf8mb4_unicode_ci` — **PASS**.
- **Migrations**: `_sqlx_migrations` có 2 migration additive (`20261126000001_create_ec_sessions`, `20261126000002_create_ec_background_jobs`), cả 2 `success = 1`, không có destructive migration — **PASS**.
- **Bảo toàn dữ liệu cũ**: 87 bảng, 32 users seeded (gồm `SUPER_ADMIN`, `FINANCE_ADMIN`, `SUPPORT_ADMIN`, `VIEWER`, `TEACHER`, `STUDENT` với hash `$2y$12$`), 38 classes, 4 quizzes, 1 quiz_assignment, 5 assignments được giữ nguyên — **PASS**.
- **Tương thích tiếng Việt UTF-8**: Tạo tài khoản (`Cô Nguyễn Thị Kiểm Thử`), lớp học (`Lớp Toán 10A — Tiếng Việt UTF-8`), ngân hàng câu hỏi, câu hỏi, bài giảng, bài tập, bài đăng lớp qua API và hiển thị đúng trên trình duyệt — **PASS**.
- **Lỗi tương thích dữ liệu cũ phát hiện & đã sửa**:
  - `classes.join_policy` chứa `'OPEN'` trong DB cũ nhưng Rust chỉ kiểm tra `'AUTO_APPROVE'` (`BUG-002` — **Fixed**).
  - `quiz_assignments.status` chứa `'ACTIVE'` trong DB cũ nhưng Rust chỉ kiểm tra `'PUBLISHED'` (`BUG-003` — **Fixed**).
  - `questions.type` chứa `'FILL_BLANK'` trong DB cũ nhưng Rust chưa chấp nhận (`BUG-011` — **Fixed**).

---

## 5. Kết quả kiểm thử theo Vai trò (RBAC)

- **Chưa đăng nhập (Anonymous)**: 16/16 endpoint bảo vệ (`/api/v1/me`, `/api/v1/classes`, `/api/v1/quizzes`, `/api/v1/admin/*`, ...) đều trả **HTTP 401** — **PASS**.
- **Giáo viên (`TEACHER`)**:
  - Đăng ký (tự động gắn gói `FREE` + mã khôi phục 48 ký tự hex 192-bit), đăng nhập, đăng xuất, làm mới trang (F5) giữ phiên — **PASS**.
  - Tạo lớp, xem danh sách lớp, xem danh sách thành viên, tạo ngân hàng câu hỏi, tạo/xóa câu hỏi, tạo/xóa bài tập, tạo bài giảng, đăng bài lên bảng tin lớp, xem gói dịch vụ & trạng thái Drive — **PASS**.
  - Chặn truy cập `/api/v1/admin/*` (**HTTP 403**) và chặn làm bài thi học sinh `/api/v1/attempts/start/*` (**HTTP 403**) — **PASS**.
- **Học sinh (`STUDENT`)**:
  - Đăng ký, đăng nhập, đăng xuất, F5 giữ phiên, tham gia lớp `AUTO_APPROVE` và lớp `OPEN` (`IELTS11`) → trạng thái `ACTIVE` — **PASS**.
  - Chặn IDOR đọc danh sách thành viên lớp (`/api/v1/classes/{id}/members` → **HTTP 403**), chặn truy cập `/api/v1/quizzes`, `/api/v1/question-banks`, `/api/v1/lessons`, `/api/v1/subscription`, `/api/v1/admin/*` (**HTTP 403**) — **PASS**.
- **Quản trị (`SUPER_ADMIN`, `FINANCE_ADMIN`, `SUPPORT_ADMIN`, `VIEWER`)**:
  - Các endpoint `/api/v1/admin/*` đều chặn non-admin bằng `403`, nhưng chưa có UI quản trị riêng trên frontend (`GAP-001`) và tài khoản seeded chưa cung cấp mật khẩu plaintext để test luồng đăng nhập admin thực tế (**BLOCKED** cho live admin login; đã xác minh code RBAC `is_admin()`).

---

## 6. Kết quả kiểm thử API & Hợp đồng EasyCheck

- **EasyCheck Legacy API (`https://api.easycheck.io.vn/api/v1/easyconnect`)**: Theo quy định kiến trúc bắt buộc trong `AGENTS.md` và `EASYCHECK_INTEGRATION_REMOVAL.md`, tích hợp EasyCheck đã bị **loại bỏ hoàn toàn**. Kiểm thử thực tế xác nhận **HTTP 404** trên toàn bộ `/api/v1/attendance`, `/auth/google/link`, `/portal/connect.html`, `/diem-danh`, `/hoc-phi`, `/phu-huynh`, `/easyconnect-va-easycheck`, `/api/v1/easyconnect/*`.
- **EasyConnect Rust API v1 (30 endpoints)**:
  - Auth, Classrooms, Question Bank, Assignments, Resources/Feed, Billing/Packages, Notifications, Tenants Manifest, Google Drive Status, Health/Metrics/Swagger UI đã được kiểm thử thực tế trên `http://127.0.0.1:8091`.
  - Không lộ khóa chính `u64` nội bộ (`id`) trong JSON response (chỉ dùng ULID `public_id` 26 ký tự).
  - Cookie `easyconnect_session`: `HttpOnly; SameSite=Lax; Path=/; Max-Age=7200` (host-only, không có `Domain=.easycheck.io.vn`).

---

## 7. Kết quả kiểm thử Trình duyệt Desktop & Mobile

- **Desktop (`1280×800`)** trên cả `http://127.0.0.1:5173` và single-origin `http://127.0.0.1:8091`:
  - Home, Login, Register (hiện mã khôi phục 1 lần), Teacher Dashboard, Student Dashboard hoạt động trơn tru, F5 giữ phiên, **0 console errors**, **0 failed network requests** sau khi sửa.
  - Đã sửa thiếu liên kết `Đăng ký` trên Home & Login (`BUG-009`), sửa nút quay lại khi lỗi ở QuizPlayer (`BUG-008`), và sửa phục vụ SPA từ `:8091` (`BUG-001`).
- **Mobile & Tablet (`360×800`, `390×844`, `768×1024`)**:
  - Trước khi sửa: Header `/student/dashboard` bị đè chữ giữa tên thương hiệu `EasyConnect` và tên người dùng trên `360×800` & `390×844`, nút `Đăng xuất` bị xuống 2 dòng và chỉ cao `40px` (`BUG-012`).
  - Sau khi sửa: Không còn tràn ngang (`overflowsVp: false`), khoảng cách sạch `8px` giữa logo và tên người dùng cắt gọn (`truncate`), nút `Đăng xuất` 1 dòng cao `44px` trên cả `360×800` và `390×844`.

---

## 8. Kết quả Bảo mật

| Hạng mục | Kết quả | Chi tiết |
|---|---|---|
| SQL Injection (login probe `' OR '1'='1`) | **PASS** | Trả `422 Validation Error`; toàn bộ truy vấn dùng SQLx bind parameter |
| IDOR (Student đọc roster lớp) | **PASS** | Trả `403 Forbidden` |
| Session revocation sau logout | **PASS** | Xóa bản ghi `ec_sessions`, request tiếp theo trả `401 Unauthorized` |
| Session fixation | **PASS** | Tạo mới 256-bit `sid` mỗi lần login |
| Cookie attributes | **PASS (dev)** | `HttpOnly; SameSite=Lax; Path=/`; `Secure` bật tự động khi `APP_ENV=production` |
| Login Rate Limiting | **PASS (Fixed)** | Đã bổ sung `auth_rate_limit` (5 lần/IP/10 phút → `429 Too Many Requests`) |
| Security Headers | **PASS** | `X-Content-Type-Options: nosniff`, `X-Frame-Options: SAMEORIGIN`, `Referrer-Policy`, `Permissions-Policy`, `X-Robots-Tag: noindex` trên route riêng tư |
| CSRF validation middleware | **OPEN (P1)** | `csrf_token` đã tạo & lưu nhưng chưa có middleware kiểm tra `X-CSRF-Token` trên mutation requests |
| CORS allowlist middleware | **OPEN (P1)** | Chưa gắn `CorsLayer` theo bảng `tenant_domains` cho custom domains |

---

## 9. Kết quả Hiệu năng (Đo thực tế trên `127.0.0.1:8091`)

- **Thời gian khởi động backend (release)**: < 1 giây.
- **Bộ nhớ tiến trình `easyconnect-server.exe`**: Working Set **24.02 MB**, Private Memory **3.39 MB**, CPU tích lũy **0.078 s**.
- **Độ trễ API (`GET /api/v1/packages`, 20 request tuần tự qua MySQL)**: `min = 9 ms`, `avg = 13.5 ms`, `p95 = 21 ms`, `max = 36 ms`.
- **Tải đồng thời (`GET /health/ready`, 10 request song song)**: 10/10 HTTP `200`, độ trễ mỗi request `90–119 ms` (bao gồm overhead khởi tạo PowerShell job).
- **Lỗi 5xx (`/metrics`)**: `easyconnect_http_errors_5xx_total = 0` trên 106+ request; MySQL connection pool giữ ổn định 3 kết nối.
- *(Lưu ý: Không khẳng định nhanh hơn PHP cũ vì chưa chạy benchmark đối chứng cùng điều kiện.)*

---

## 10. Kết luận & Vấn đề còn tồn tại

Lõi backend Rust + Vue 3 vận hành ổn định, nhẹ tài nguyên, bảo toàn dữ liệu cũ và đã khắc phục toàn bộ lỗi kỹ thuật phát hiện trong quá trình kiểm thử thực tế (`BUG-001`–`BUG-005`, `BUG-008`–`BUG-012`). Tuy nhiên, hệ thống **chưa đạt điều kiện cắt chuyển production toàn diện** do:
1. Thiếu độ phủ tính năng UI/API so với hệ thống PHP cũ (`GAP-001` — mới có 5 view Vue 3 và 30 API endpoint; chưa có UI Chi tiết lớp, Tạo/Sửa/Import đề kiểm tra, Chấm bài, Bảng điểm, Quản trị).
2. Còn 2 hạng mục bảo mật mở: CSRF validation middleware (`BUG-006`) và CORS allowlist cho custom tenant domains (`BUG-007`).
3. Chưa thực hiện kiểm thử tích hợp Google OAuth/Drive thực tế và cấu hình HTTPS/WinSW production (thiếu credentials & cần phê duyệt G2).

# EasyConnect Rust — Bug & Gap Report

> **Last Updated:** 2026-11-26  
> **Scope:** Live API, Database, Security, Desktop & Mobile Browser QA on `easyconnect-rust`

| ID | Module | Mức độ | Nguyên nhân | Trạng thái |
|---|---|---|---|---|
| BUG-001 | `backend/app` (SPA Serving) | **P0** | Rust server trên `127.0.0.1:8091` không phục vụ `frontend/dist` & SPA fallback dù Apache reverse proxy chuyển toàn bộ `/` về `:8091`, gây lỗi `404` khi mở `/` hoặc F5. Đã sửa bằng `ServeDir::new(dist).fallback(ServeFile::new(index.html))` đồng thời giữ cứng `404` cho `/api/*` và các route EasyCheck đã gỡ. | **Fixed** |
| BUG-002 | `modules/classrooms` | **P1** | Dữ liệu DB cũ dùng `classes.join_policy = 'OPEN'`, nhưng Rust chỉ kiểm tra `'AUTO_APPROVE'`, khiến học sinh vào lớp `OPEN` (như `IELTS11`) bị rơi vào `PENDING` thay vì `ACTIVE`. Đã cập nhật chấp nhận cả `OPEN` và `AUTO_APPROVE`. | **Fixed** |
| BUG-003 | `modules/examinations` | **P1** | Dữ liệu DB cũ dùng `quiz_assignments.status = 'ACTIVE'`, nhưng `start_attempt` chỉ cho phép `'PUBLISHED'`, chặn toàn bộ đề thi đã migrate từ PHP bằng lỗi `403`. Đã sửa cho phép cả `ACTIVE` và `PUBLISHED`. | **Fixed** |
| BUG-004 | `modules/examinations` | **P1** | `start_attempt` không khôi phục lượt làm bài `IN_PROGRESS` còn hạn mà tạo lượt mới; khi học sinh F5 trình duyệt với `attempt_limit = 1` sẽ bị khóa `403`. Đã sửa khôi phục lượt `IN_PROGRESS` đang mở cùng câu trả lời đã lưu. | **Fixed** |
| BUG-005 | `middleware` (Rate Limit) | **P1** | Chưa có rate limiting trên `POST /api/v1/auth/login` (6 lần sai mật khẩu liên tiếp đều trả `422`, không trả `429`). Đã bổ sung `auth_rate_limit` giới hạn 5 lần/IP/10 phút → HTTP `429` + regression test. | **Fixed** |
| BUG-006 | `middleware` + `frontend/api` (CSRF) | **P1** | `csrf_token` được sinh và lưu trong `ec_sessions`, nhưng backend chưa có middleware xác thực header `X-CSRF-Token` trên các request thay đổi dữ liệu dùng cookie và frontend chưa gửi header này. | **Open** |
| BUG-007 | `backend/app` (CORS) | **P1** | Chưa cấu hình `CorsLayer` theo allowlist (`connect.easycheck.io.vn` + `tenant_domains` active) cho custom tenant domains. | **Open** |
| BUG-008 | `frontend/QuizPlayerView` | **P2** | `QuizPlayerView.vue` chỉ ghi đè 1 `optionId` (lỗi với câu hỏi `MULTIPLE_CHOICE`) và không có nút quay lại khi gặp lỗi phân quyền `403`. Đã sửa hỗ trợ toggle mảng cho `MULTIPLE_CHOICE` và thêm nút `← Quay lại trang chính`. | **Fixed** |
| BUG-009 | `frontend/HomeView` & `LoginView` | **P2** | Trang chủ và trang đăng nhập không có liên kết đến `/register`; tài khoản Admin đăng nhập bị chuyển hướng sang `/student/dashboard`. Đã thêm nút `Đăng ký` trên Home & Login (điều hướng Admin vẫn phụ thuộc xây dựng trang Admin). | **Partially Fixed** |
| BUG-010 | `modules/tenants` (PWA Manifest) | **P2** | `/manifest.webmanifest` khai báo `"start_url": "/app"`, không tồn tại trong Vue Router. Đã đổi thành `"start_url": "/"`. | **Fixed** |
| BUG-011 | `modules/question_bank` | **P2** | Dữ liệu DB cũ có `questions.type = 'FILL_BLANK'`, nhưng API `create_question` từ chối loại này. Đã bổ sung `'FILL_BLANK'` vào danh sách hợp lệ. | **Fixed** |
| BUG-012 | `frontend/DashboardView` (Mobile) | **P2** | Trên viewport `360×800` và `390×844`, tên người dùng trên header bị xuống 2 dòng và đè lên logo `EasyConnect`, nút `Đăng xuất` xuống 2 dòng và chỉ cao `40px` (< `44px`). Đã sửa bằng `truncate`, `shrink-0`, `whitespace-nowrap`, `min-h-[44px]` và xác minh lại qua trình duyệt. | **Fixed** |
| GAP-001 | `backend` + `frontend` (Feature Parity) | **P0 (Cutover)** | So với `FEATURE_INVENTORY.md` của bản PHP cũ, bản Rust + Vue 3 mới hoàn thiện lõi Auth/Dashboard/QuizPlayer (5 view, 30 API); chưa triển khai đầy đủ UI/CRUD cho Chi tiết lớp, Quản lý học sinh, Tạo/Sửa/Import đề thi, Giao & Chấm bài tập, Bảng điểm, Lộ trình học, Quản trị hệ thống, và OAuth callback hoàn chỉnh. | **Open** |

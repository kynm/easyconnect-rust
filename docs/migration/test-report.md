# Kết quả kiểm thử chuyển đổi EasyConnect

Ngày 26/11/2026. Đối chiếu cục bộ dùng Laravel/SQLite fixture và Axum/MySQL staging. Browser dùng profile tạm của Microsoft Edge.

| Bộ kiểm thử | Lệnh hoặc nguồn | Kết quả |
|---|---|---|
| Định dạng Rust | `cargo fmt --all -- --check` | Pass |
| Lint Rust | `cargo clippy --workspace --all-targets --locked -- -D warnings` | Pass |
| Rust unit | `cargo test --workspace --locked -- --nocapture` | 16 Pass |
| Axum/MySQL | `backend/tests/integration_staging.rs` qua lệnh Cargo trên | 5 Pass |
| Typecheck và unit Vue | `npm run typecheck`, `npm test` tại `frontend` | Typecheck Pass, 2 Vitest Pass |
| Build Vue/PWA | `npm run build` tại `frontend` | Pass |
| Hành trình tài khoản | `node tests/e2e/guest-auth.mjs` trên bản build cùng Axum staging | Pass xác nhận mật khẩu, đăng ký, khôi phục bằng mã, đăng nhập lại, từ chối liên kết đặt lại không hợp lệ và từ chối học sinh đăng nhập vào quản trị |
| Lời mời lớp | `node tests/e2e/class-invitation.mjs` | Pass khách mở link, đăng nhập học sinh, quay lại lời mời và gửi yêu cầu chờ duyệt |
| Bảo vệ URL có mã | Tích hợp Axum trong `health_metrics_and_easycheck_removed` | Pass kiểm tra `private, no-store`, `no-referrer` và `noindex` cho lời mời và đặt lại mật khẩu |
| Điều hướng, dashboard và chi tiết lớp | `node tests/e2e/workspace-ui.mjs` trên bản build cùng Axum staging | 30 ca hiển thị Rust Pass, gồm giữ trạng thái thu gọn, đóng hộp tạo lớp bằng Esc, menu chuyên mục di động, mở tab chia sẻ và lưu tên lớp qua tải lại |
| Tham chiếu workspace | `EC_VISUAL_SCOPE=workspace` với `node tests/visual/legacy-fixture.mjs` | 30 ca hiển thị Laravel Pass trên năm màn hình. Dữ liệu tổng hợp được tạo riêng cho từng hệ thống. |
| Lưu trữ và khôi phục lớp | `wave_b_security_files_range206_comments_and_exam_upload` qua Cargo | Pass kiểm số lớp sau khi lưu trữ, gói giới hạn, gói không giới hạn và gửi lại yêu cầu khôi phục |
| Lựa chọn trắc nghiệm | `full_exam_lifecycle_score_adjust_roadmap_and_seo` và `public_options_preserve_old_answers_and_hide_grading_fields` qua Cargo | Pass dùng mã công khai qua bắt đầu, autosave, tải lại và xem kết quả, từ chối mã lạ và giữ kết quả chấm. Unit test đối chiếu câu trả lời số lưu từ trước. |
| Giao dịch nghiệp vụ | `node scripts/e2e-parity-smoke.mjs` trên Axum staging | Pass SW đã điều khiển trang, giáo viên/học sinh đăng nhập, tạo lớp và duyệt yêu cầu, giao/nộp/chấm bài tập, bảng điểm, làm và xem lại bài kiểm tra |
| Hướng dẫn và bảng giá | `node tests/e2e/public-guides-pricing.mjs` | Pass URL vai trò, tìm bài, chuyển bài, phóng to ảnh và thẻ gói từ API |
| Cài đặt PWA | `node tests/e2e/install-guide.mjs` | Pass phát hiện desktop và iPhone mô phỏng, chọn hướng dẫn khác, ảnh, poster và FAQ |
| Browser visual | `node tests/visual/home-parity.mjs` | [Xem kết quả từng lượt](visual-parity.md) |

Kiểm thử tạo tài khoản và đổi mật khẩu trên staging dùng dữ liệu tổng hợp. Test không lưu mã khôi phục và mật khẩu vào báo cáo hoặc ảnh. Cargo duy trì integration test trong `backend/tests/`. Bộ toàn trình gồm `scripts/e2e-parity-smoke.mjs` và `tests/e2e/guest-auth.mjs`.

Các ca tích hợp bên ngoài còn chờ ghi trong [vấn đề còn mở](unresolved-issues.md). Kiểm thử cục bộ không đo được tính tương đương của các bản ghi lịch sử giữa hai máy chủ.

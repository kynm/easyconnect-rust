# Kết quả kiểm thử chuyển đổi EasyConnect

## Đợt mở rộng nghiệp vụ ngày 27/11/2026

Rust đạt định dạng, Clippy với `-D warnings`, 23 unit test và 5 test tích hợp MySQL staging. Vue đạt kiểm tra kiểu, 2 Vitest và build PWA. `git diff --check` đạt.

Edge staging đạt `scripts/e2e-parity-smoke.mjs`, `guest-auth`, `class-invitation` và `workspace-ui`. Bộ giao diện workspace kiểm 30 lượt hiển thị, giữ thanh bên, chuyên mục di động và lưu cập nhật lớp qua tải lại.

| Nhóm | Bằng chứng |
|---|---|
| Nộp tệp và tự luận | MySQL và Edge. Tạo nháp đề, công bố, tải đề riêng, nộp tệp, lưu điểm nháp, kiểm học sinh chưa thấy phản hồi, công bố điểm và tải tệp phản hồi. MySQL kiểm hết hạn, quyền tải tệp và gửi lại cùng mã yêu cầu. |
| Khảo thí | MySQL kiểm tự lưu câu viết qua tải lại, không lộ đáp án, từ chối học sinh gọi API chấm và xuất điểm tổng đúng. Edge kiểm trắc nghiệm theo giờ mở/đóng, tự lưu, điều chỉnh điểm và toàn trình thi viết từ nhập câu trả lời đến đọc điểm và nhận xét sau khi giáo viên chấm. |
| Lớp và lộ trình | MySQL kiểm quyền gỡ học sinh, học sinh không còn truy cập lớp sau khi bị gỡ, mục riêng, điểm và phản hồi nháp. Edge kiểm tạo giai đoạn, giao mục, chấm và tiến độ đã công bố. |
| Ngân hàng và nhập đề | MySQL kiểm mỗi chỗ trống chỉ nhận một câu và từ chối chốt đề với phiên bản cũ hoặc đáp án chưa được xác nhận. Edge kiểm nhập TXT, chỉnh sửa, lưu, mở lại và tạo đề. DOCX/XLSX được kiểm ở unit test bộ phân tích. |
| VietQR và quản trị | Unit test kiểm QR gắn tài khoản, số tiền và mã đơn. MySQL kiểm quyền duyệt tài chính, đơn gia hạn, hủy đơn, biên nhận và các thao tác quản trị bị từ chối với vai trò không phù hợp. |
| Drive | Unit test kiểm state đến đúng phiên và còn hạn. MySQL kiểm tạo URL OAuth và từ chối callback thiếu cookie. Trao đổi với Google, đồng bộ tệp và thu hồi quyền thật còn cần tài khoản sandbox. |
| Web Push | Unit test kiểm URL nhà cung cấp và payload đã mã hóa/ký. MySQL kiểm bật cấu hình, đăng ký lặp trả cùng mã và hủy đúng người dùng. Edge dùng sự kiện tổng hợp để kiểm service worker hiển thị thông báo. Việc gửi tới dịch vụ push thật còn chờ cấu hình nghiệm thu. |

## Đợt bổ sung chức năng

Đường cơ sở `develop` tại `9b3ec3f` và các thay đổi trong workspace. `cargo fmt --all -- --check`, Clippy với `-D warnings`, 18 unit test Rust, 5 test tích hợp MySQL staging, Vue typecheck, 2 Vitest và build PWA đều đạt. Ca MySQL kiểm ràng buộc sửa bài tập khi đã giao, token CSRF thiếu hoặc sai, cookie ghi nhớ, liên kết đặt lại một lần và thu hồi phiên, giờ mở/đóng bài thi, giữ snapshot nhóm qua tải lại và xem lại, cùng lưu chính sách điểm.

Edge staging đạt bốn bộ `guest-auth`, `class-invitation`, `e2e-parity-smoke` và `workspace-ui`, gồm 30 lượt hiển thị workspace. Luồng nghiệp vụ kiểm sửa bài tập trước khi giao, lịch thi, tự lưu sau tải lại và điểm đã điều chỉnh bên học sinh.

Ca DNS dùng dữ liệu TXT tổng hợp để kiểm tra khớp chính xác. Luồng reset dùng tài khoản và liên kết tổng hợp. Gửi/nhận SMTP thật, DNS/HTTPS cho tên miền sandbox và tích hợp Cloudflare vẫn chờ cấu hình môi trường.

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

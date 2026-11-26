# Kiểm thử đồng bộ Production

Ngày 26/11/2026. Frontend Vue và Axum cùng chạy tại `http://127.0.0.1:18091`. MySQL 8.0.46 trả readiness thành công và xác nhận hai migration SQLx đã áp dụng trên `easyconnect_rust_staging`.

| Kiểm tra | Lệnh hoặc bằng chứng | Kết quả |
|---|---|---|
| Định dạng | `cargo fmt --all -- --check` | Đạt |
| Kiểm tra và lint Rust | `cargo check --workspace --locked` và `cargo clippy --workspace --all-targets --locked -- -D warnings` | Đạt |
| Rust + MySQL | `cargo test --workspace --locked -- --nocapture` với `DATABASE_URL` staging | 16 unit và 5 tích hợp đạt, không ghi nhận bỏ qua MySQL |
| Build backend | `cargo run --locked --bin easyconnect-server` | Debug build và server sẵn sàng |
| Frontend | `npm run typecheck`, `npm test`, `npm run build` | Typecheck, 2 Vitest và Vite/PWA build đạt |
| Frontend dev | `npm run dev -- --host 127.0.0.1 --strictPort` tại `127.0.0.1:5173` | Proxy staging trả readiness thành công và `/app` trả 302 đến `/login` |
| Edge, giao diện công khai | 13 route × 5 viewport × 2 hệ thống | 130 lượt điều hướng HTTP 200 sau chuyển hướng. Không phát hiện tràn ngang, lỗi JavaScript/console hoặc lỗi request cùng origin trong các lượt đo. [Ảnh](production-ui-comparison.md) |
| Edge, thao tác cục bộ | `node scripts/e2e-parity-smoke.mjs` | Menu mobile, PWA với service worker đang chạy, giáo viên đăng nhập/tạo lớp, học sinh đăng nhập/vào lớp bằng mã và giữ dữ liệu khi tải lại |
| Hồi quy khảo thí | `full_exam_lifecycle_score_adjust_roadmap_and_seo` | Quan sát thất bại với `ACTIVE` trước sửa. Sau sửa, `PUBLISHED` và `ACTIVE` xuất hiện, `CLOSED` vắng mặt. Tiếp tục chạy lượt làm, lưu, nộp lặp và điều chỉnh điểm |
| Hồi quy manifest | `health_metrics_and_easycheck_removed` | Thiếu định danh rõ và điểm vào `/app` trước sửa. Sau sửa, xác nhận cả hai giá trị trong JSON |
| Hồi quy bài tập | `node scripts/e2e-parity-smoke.mjs` | Trước sửa, trang bài tập học sinh nhận HTTP 500 do MySQL báo lỗi 3065 ở truy vấn `DISTINCT` và `ORDER BY`. Sau sửa, Edge nhận HTTP 200 và hiển thị màn hình danh sách với tài khoản thử chưa có bài được giao |

SQLx có cảnh báo kiểm tra một số kết nối khi trả về pool trong một lượt chạy browser cục bộ. Chưa xác định nguyên nhân hoặc tác động dài hạn. Báo cáo đã giới hạn việc đánh giá lỗi trình duyệt trong từng lượt quan sát.

## Kiểm thử sau khi có phiên giáo viên

- Quan sát trực tiếp chín route giáo viên và chi tiết lớp Production, mở biểu mẫu tạo lớp và giao bài. Phiên kiểm chứng ghi chỉ chạy trên MySQL staging có sẵn.
- Kiểm thử MySQL dùng tài khoản tổng hợp cho yêu cầu vào lớp bằng mã, lời mời yêu cầu duyệt, chống yêu cầu trùng, từ chối, phát hành theo học sinh được chọn, nộp lại bị chặn và xem điểm sau chấm.
- Kiểm thử khảo thí bao phủ khôi phục lượt thi và đáp án đã lưu, điểm nộp lặp, chính sách sau khi đóng và giáo viên công bố, đáp án bị ẩn theo chính sách, báo cáo phổ điểm và câu đúng.
- `node scripts/e2e-parity-smoke.mjs` chạy qua menu mobile, tạo lớp, yêu cầu/duyệt tham gia, giao và nộp bài văn bản, chấm, xem điểm và bảng điểm lớp. Sau đó giáo viên tạo câu hỏi, tạo đề và giao đề ở 1366×768. Học sinh ở 390×844 lưu đáp án, tải lại, nộp bài và xem đáp án khi được công bố. Các trạng thái chính không tràn ngang và kịch bản không thu được lỗi JavaScript hoặc HTTP 5xx.
- Đã tái hiện lỗi HTTP 500 khi xem lại snapshot vì truy vấn tên cột không tồn tại, và khi tải lại lượt thi vì kiểu Rust `NaiveDateTime` không tương thích cột MySQL `TIMESTAMP`. Bộ hồi quy dùng schema PHP thực tế.
- Schema được kiểm tra chỉ đọc qua `information_schema`. Hai schema đều có đủ 11 bảng và 145 cột trong phạm vi cập nhật, khớp kiểu và nullability.

Các luồng học sinh và quản trị Production, chấm điểm đối chứng cùng dữ liệu, làm bài với đủ dạng câu, import qua giao diện, gói thanh toán sandbox, OAuth/Drive sandbox, khả năng truy cập đầy đủ và thiết bị di động thật chưa đạt nghiệm thu. Xem [ma trận](production-parity-matrix.md) để biết phạm vi.

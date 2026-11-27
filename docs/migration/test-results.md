# Kết quả kiểm thử ngày 27/11/2026

Axum và MySQL staging chạy cục bộ, Vue được build ở chế độ production. Puppeteer chạy Edge với profile tạm, dữ liệu đăng ký tổng hợp và các workspace riêng. Kịch bản HTTPS dùng đúng hostname staging.

| Bộ kiểm | Điều kiện và thao tác | Kết quả |
|---|---|---|
| Cargo fmt và Clippy | Workspace, khóa dependency, tất cả target, cảnh báo là lỗi | Đạt cả hai lệnh. |
| Cargo test | `cargo test --workspace --locked -- --nocapture` | 23 unit test và 5 ca MySQL. Ca tích hợp kết nối và chạy với schema staging. |
| Vue | `npm run typecheck`, `npm test`, `npm run build` | Kiểm tra kiểu và build đạt, 2 Vitest đạt. |
| Đăng ký và phiên local | `node tests/e2e/guest-auth.mjs` | Đạt sau khi thêm menu. Trước sửa, test thất bại vì nút menu tài khoản không xuất hiện. Kịch bản còn kiểm ghi nhớ, khôi phục, đăng xuất, quay lại workspace và cổng quản trị từ chối học sinh. |
| Lời mời lớp local | `node tests/e2e/class-invitation.mjs` | Khách mở link, học sinh đăng nhập, được trả lại đúng lời mời và thấy yêu cầu chờ duyệt. |
| Lớp, bài tập và bài thi local | `node scripts/e2e-parity-smoke.mjs` | Tạo lớp, duyệt học sinh, nhập TXT, giao lộ trình, nộp văn bản và PDF, chấm, công bố, thi trắc nghiệm và câu viết. Xác nhận mẫu 1 học sinh, 1 tài liệu, 3 bài tập, 3 bài kiểm tra. |
| Workspace local | `node tests/e2e/workspace-ui.mjs` | 40 lượt hiển thị trên 8 viewport. Điều hướng, sidebar, hộp thoại và sửa lớp qua tải lại đạt. |
| Hướng dẫn, bảng giá và PWA local | `public-guides-pricing.mjs` và `install-guide.mjs` | Hai bộ đạt. Test PWA cũ chờ QR cố định của PHP. Ca cập nhật dùng URL staging và xác nhận ảnh QR cố định không xuất hiện trên Rust staging. |
| Tài khoản giáo viên HTTPS | `node tests/e2e/comparison-auth.mjs` | Đạt đăng ký, cookie Secure/HttpOnly chỉ thuộc hostname, reload giữ phiên, menu 390 × 844 và 1440 × 900, đăng xuất và đăng nhập lại. |
| Nghiệp vụ cốt lõi HTTPS | `node scripts/e2e-parity-smoke.mjs --comparison` | Đạt luồng lớp, thành viên, tệp, lộ trình, bài tập, khảo thí, chấm và mẫu đủ số lượng. Lượt đầu phát hiện test thao tác checkbox khi fieldset còn bị khóa trong lúc tải. Lượt chạy lại chờ checkbox sẵn sàng và xác minh giá trị được cập nhật trước khi lưu. |
| Giao diện công khai hai tên miền | `node tests/visual/home-parity.mjs --public-domains` | 96/96 lượt hiển thị đạt trên 8 viewport. Ghi riêng 14 lượt tương tác với Alpine ở PHP còn chặn, gồm 6 lượt menu và 8 lượt hộp xem ảnh. Lượt đầu chờ trang tải nhưng ảnh hero Rust chưa sẵn sàng ở 390 px. Lượt cuối chờ ảnh nạp thành công trước khi đo. |

Chạy các bộ e2e local với `EC_E2E_ORIGIN=http://127.0.0.1:18091` và một origin Axum/MySQL staging đã sẵn sàng. Ảnh tổng hợp ở [thư mục bằng chứng](../../target/migration-qa) và [ảnh workspace](../../target/visual-parity/workspace). Ma trận lượt hiển thị và trạng thái Alpine nằm ở [kết quả JSON](../../target/migration-qa/public-domains.json). Log và ảnh kiểm thử được giữ ngoài Git.

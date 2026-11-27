# Báo cáo đối chiếu EasyConnect Rust

Ngày 27/11/2026. Laravel production được khảo sát qua phiên Edge giáo viên ở chế độ chỉ đọc. Rust được kiểm ở origin Axum/MySQL staging và tên miền HTTPS staging. Phần đối chiếu dùng baseline Git `9b3ec3f` cùng các thay đổi đang có trong workspace.

Đã bổ sung menu tài khoản cho người đã đăng nhập và đưa bản build lên Worker staging của tên miền Rust. Trình duyệt đã xác minh hành trình tài khoản giáo viên, lớp, bài tập và bài thi trên HTTPS. Lớp tổng hợp tái hiện số lượng quan hệ của lớp mẫu và có kết quả kiểm thử nộp bài, chấm điểm và hiển thị kết quả.

| Chỉ số | Kết quả |
|---|---|
| Nhóm chức năng phát hiện | 35 nhóm trong kiểm kê. Có 33 nhóm trong phạm vi và 2 nhóm tích hợp EasyCheck được loại theo quy định dự án. |
| Nhóm có một phần luồng được kiểm chứng | 18 nhóm. |
| Nhóm tương thích hoàn toàn | Chưa đủ bằng chứng để chốt theo từng nhóm trên cả hai hệ thống. |
| Nhóm còn thiếu hoặc có lỗi | Backlog đã xác định các hạng mục cụ thể. Chưa đủ kiểm chứng để chốt số lượng cho toàn bộ 33 nhóm. |
| Chức năng sửa trong đợt này | 1 chênh lệch sản phẩm ở menu trang chủ. Có thêm cập nhật kịch bản và dữ liệu kiểm thử. |
| Kiểm thử tự động | 30/30 ca Rust, MySQL và Vue. 6/6 bộ trình duyệt local và 2/2 bộ nghiệp vụ HTTPS đạt ở lượt cuối. Có 40 lượt hiển thị workspace và 96/96 lượt hiển thị công khai. 14 lượt tương tác Alpine trong PHP được ghi là bị chặn. |
| Mức độ tương thích | Chưa xác định. 18/33 nhóm có bằng chứng một phần, đây là độ bao phủ quan sát. |

## Cập nhật môi trường so sánh

Worker `easyconnect-rust-staging` nhận bản mới bằng triển khai version. Đã đối chiếu tên và loại của mọi binding trước khi chuyển lưu lượng staging. Bản trước là `6b8376fd-9d23-4e8d-86ca-123158f80731`, bản mới là `1340cb08-51d2-40e3-b076-3c55062eb820`. Bản sao hai file điều phối frontend tại origin local nằm trong `D:/services/easyconnect-rust-staging/backups/frontend-parity-20261127-100618`. Rust phục vụ bundle mới với JavaScript hợp lệ và readiness trả HTTP 200.

## Phần còn mở

Tiêu chí nghiệm thu toàn bộ còn mở cho dữ liệu lịch sử, quyền tenant, các tích hợp sandbox và ma trận giao diện của PHP theo đủ vai trò. Xem [ma trận chức năng](feature-parity.md), [quy tắc nghiệp vụ](business-logic.md), [đối chiếu giao diện](ui-comparison.md), [mapping dữ liệu](data-mapping.md), [kết quả kiểm thử](test-results.md) và [hạng mục còn mở](known-issues.md).

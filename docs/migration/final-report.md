# Báo cáo chuyển đổi EasyConnect

Trạng thái ngày 26/11/2026: **chưa đạt nghiệm thu toàn hệ thống**.

| Tiêu chí | Bằng chứng |
|---|---|
| Mục route Laravel đã kiểm kê | 258 từ Artisan, gồm 97 mục dưới `/api/`. |
| Route khớp đường dẫn | 109 mục gồm 53 Axum và 56 Vue. Có 11 mục ánh xạ qua đường dẫn khác, gồm 10 ứng viên từ audit và POST đặt lại mật khẩu. Các số này đo độ phủ ánh xạ. [Bản đồ route](route-mapping.md). |
| Route chưa xác định ánh xạ | 116 mục. Còn 12 mục hạ tầng Laravel và 10 mục bị loại theo phạm vi EasyConnect độc lập. |
| Nhóm chức năng phát hiện | 35 nhóm theo kiểm kê PHP. Cần phân rã thêm các thao tác Livewire để đếm chi tiết. |
| Chức năng chuyển và xác minh | Đã xác minh các hành trình staging được liệt kê trong báo cáo test. Số nhóm đạt hoàn toàn và số nhóm còn thiếu chưa xác định. |
| Trang đã chụp đối chiếu | 36 URL công khai (gồm 16 bài hướng dẫn) và 5 màn hình có phiên trên cả hai hệ thống. |
| Trang còn sai khác | Ít nhất 6 màn hình có sai khác đã xác nhận bằng ảnh, gồm đăng nhập và cả 5 màn hình có phiên đã chụp. Cần đối chiếu từng trạng thái để có số đầy đủ. |
| Pass, Fail, Blocked | 432 ca render công khai và 60 ca render có phiên Pass. Bộ render ghi 0 Fail. Có 107 trạng thái Laravel Blocked. Cargo đạt 16 unit và 5 tích hợp. Vue đạt 2 test. [Báo cáo kiểm thử](test-report.md), [bằng chứng visual](visual-parity.md). |
| P0/P1 còn mở | 2 nhóm P0 và 5 nhóm P1 trong [sổ vấn đề](unresolved-issues.md). Các số này đếm nhóm đã ghi nhận. |

Phần còn lại gồm các trang chưa chuyển, các màn hình có phiên và toàn bộ xác minh tương đương API, dữ liệu và phân quyền. Giữ thứ tự hoàn tất UI, kiểm thử UI, chuyển logic, đối chiếu chức năng và kiểm thử hồi quy tổng thể.

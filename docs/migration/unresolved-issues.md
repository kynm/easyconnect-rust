# Vấn đề còn mở

| Mức | Bề mặt | Bằng chứng hoặc việc còn thiếu |
|---|---|---|
| P0 | Khôi phục qua email | Đã nối form yêu cầu và màn hình đặt lại vào API Rust. Handler yêu cầu hiện ghi hash vào bảng reset nhưng chưa gọi dịch vụ gửi thư. Hành trình nhận liên kết và dùng mã hợp lệ qua email còn chờ backend và sandbox. |
| P0 | Hành trình và quyền xuyên tenant | Cần xác minh tài khoản, vai trò chuyên biệt, dữ liệu học sinh và callback OAuth trên tenant sandbox. |
| P1 | Điều hướng và phiên | Menu tài khoản trên trang chủ đăng nhập, thương hiệu tenant, ghi nhớ đăng nhập và Google dành riêng cho quản trị chưa được chuyển đầy đủ. |
| P1 | Màn hình nghiệp vụ | Dashboard, lớp, học liệu, bài tập, ngân hàng câu hỏi, nhập đề, khảo thí, gói dịch vụ và quản trị còn thiếu đối chiếu tab/modal, trạng thái tương tác và ảnh đủ sáu viewport. |
| P1 | API và dữ liệu | Cần điều tra 116 mục chưa xác định ánh xạ và kiểm request/response/side effects cho từng mục đã có ứng viên. Số route chưa xác định không đủ để đếm chức năng thiếu. |
| P1 | Dịch vụ phụ thuộc | Google Sign-In, Google Drive, email, Web Push, VietQR và tên miền tùy biến còn thiếu kiểm thử môi trường chuyên biệt. |
| P1 | Môi trường tham chiếu | Các màn hình khách dùng Alpine có thể hiển thị drawer hoặc lớp phủ khi fixture chưa khởi tạo JavaScript. Ảnh nguyên trạng và ảnh chuẩn hóa được lưu riêng. So sánh trực tiếp tương tác trên Laravel còn chờ. |

Sổ này ghi các nhóm vấn đề đã nhận diện trong lượt audit, bao gồm những nhóm còn cần chia thành lỗi cụ thể theo màn hình.

Đã đóng lỗi hạn mức khi khôi phục lớp. Kịch bản MySQL xác nhận cùng một lớp bị giới hạn khi gói cho phép hai lớp và được khôi phục khi hạn mức là NULL. Số lớp đang hoạt động được cập nhật sau khi lưu trữ hoặc khôi phục. [Báo cáo kiểm thử](test-report.md).

Đã sửa trường khóa nội bộ trong danh sách lựa chọn của bài thi và trong đáp án trắc nghiệm trả qua API. Lựa chọn nhận `public_id` ổn định theo lượt, câu và thứ tự trong snapshot. Autosave đổi về mã lưu trữ để dùng bộ chấm hiện có. Các dạng câu và dữ liệu cũ ngoài phạm vi trắc nghiệm đã kiểm thử vẫn cần đối chiếu. [Hợp đồng API](api-parity.md).

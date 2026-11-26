# Đối chiếu quy tắc nghiệp vụ

Quy tắc PHP lấy từ kiểm kê `BUSINESS_RULES.md`, `ROUTE_INVENTORY.md`, `EASYCHECK_INTEGRATION_REMOVAL.md` và mã nguồn của bản PHP bên cạnh workspace. `easyconnect-api(1).md` mô tả hợp đồng tích hợp EasyCheck cũ, bao gồm Connection Code và phiên kết nối nhanh. Các tính năng tích hợp đó nằm ngoài phạm vi chuyển sang Rust theo AGENTS.md.

| Quy tắc | Kết quả xác minh |
|---|---|
| Quyền lớp học và cách tham gia | Kiểm tra cả yêu cầu theo mã lưu ở `class_members` và lời mời lưu ở `class_join_requests`. Đã xác minh mã lớp ở trạng thái chờ, giáo viên duyệt, link yêu cầu duyệt không tạo bản ghi trùng và từ chối giữ trạng thái thành viên nhất quán. Còn luồng quota hết hạn và chia sẻ QR. |
| Danh sách bài kiểm tra cũ | Giá trị `ACTIVE` tồn tại ở dữ liệu PHP và đã được trình bắt đầu lượt thi Rust chấp nhận. Sau bản sửa, API danh sách của học sinh trả cả `ACTIVE` và `PUBLISHED` trong lớp đang hoạt động, giữ `CLOSED` ngoài danh sách. |
| Snapshot, thời gian và chấm điểm | Test staging chạy tạo đề, phát hành, bắt đầu lượt, kiểm tra lựa chọn không chứa đáp án đúng, lưu, nộp hai lần và điều chỉnh điểm. Bộ đơn vị kiểm tra chấm trắc nghiệm. Cần thêm dữ liệu mẫu Production đã được phép cho thời hạn, chỉnh sửa nguồn sau snapshot, nhóm câu, các loại câu và điểm từng phần. |
| Công bố điểm và đáp án | Nộp bài, xem lại, danh sách lượt làm và hồ sơ dùng cùng quy tắc phân quyền điểm. Hỗ trợ cấu hình PHP `IMMEDIATELY`, `AFTER_CLOSE`, `TEACHER_PUBLISH`, `NEVER` cùng giá trị Rust `AFTER_SUBMIT` đã lưu. Xem xét thời điểm đóng riêng và các câu còn chờ chấm. Kết quả bị trì hoãn trả `final_score: null`. Tính điểm, snapshot và bộ đếm thời gian vẫn dùng đường xử lý hiện hành. |
| Bài tập | Giáo viên giao cho cả lớp hoặc học sinh đang học được chọn, Rust lưu trên đúng bảng phát hành PHP. Cập nhật lần giao giữ ID phát hành. Học sinh nộp văn bản, chịu hạn mở, hạn nộp và quyền nộp lại phía server. Giáo viên xem bài nộp/chấm, học sinh xem điểm và nhận xét. Còn nộp tệp phiên bản, bài tự luận, chấm nháp và thông báo tự động. |
| Nhập đề và học liệu | Test cục bộ xác minh parsing DOCX/XLSX và tải tệp theo HTTP Range. Cần đối chiếu các bản nháp nhập đề, xác nhận đáp án, câu đọc hiểu và thao tác Drive sandbox. |

Điểm kỳ vọng trong test Rust là fixture cục bộ. Phiên giáo viên Production dùng để đọc giao diện thực tế và đối chiếu các thao tác có sẵn. Bộ dữ liệu so điểm giữa hai bản, tài khoản học sinh Production và thử nghiệm ghi Production chưa có trong phạm vi đã kiểm chứng.

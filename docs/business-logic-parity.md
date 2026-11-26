# Đối chiếu quy tắc nghiệp vụ

Quy tắc PHP lấy từ kiểm kê `BUSINESS_RULES.md`, `ROUTE_INVENTORY.md`, `EASYCHECK_INTEGRATION_REMOVAL.md` và mã nguồn của bản PHP bên cạnh workspace. `easyconnect-api(1).md` mô tả hợp đồng tích hợp EasyCheck cũ, bao gồm Connection Code và phiên kết nối nhanh. Các tính năng tích hợp đó nằm ngoài phạm vi chuyển sang Rust theo AGENTS.md.

| Quy tắc | Kết quả xác minh |
|---|---|
| Quyền lớp học và cách tham gia | MySQL staging kiểm tra đăng nhập hai vai trò, vào lớp bằng mã, từ chối học sinh đọc danh sách thành viên và làm mới phiên. Quota hết hạn, duyệt thành viên và QR cần đối chiếu trực tiếp. |
| Danh sách bài kiểm tra cũ | Giá trị `ACTIVE` tồn tại ở dữ liệu PHP và đã được trình bắt đầu lượt thi Rust chấp nhận. Sau bản sửa, API danh sách của học sinh trả cả `ACTIVE` và `PUBLISHED` trong lớp đang hoạt động, giữ `CLOSED` ngoài danh sách. |
| Snapshot, thời gian và chấm điểm | Test staging chạy tạo đề, phát hành, bắt đầu lượt, kiểm tra lựa chọn không chứa đáp án đúng, lưu, nộp hai lần và điều chỉnh điểm. Bộ đơn vị kiểm tra chấm trắc nghiệm. Cần thêm dữ liệu mẫu Production đã được phép cho thời hạn, chỉnh sửa nguồn sau snapshot, nhóm câu, các loại câu và điểm từng phần. |
| Công bố điểm và đáp án | PHP `StudentLearningResultService` kiểm tra trạng thái chấm và ba mốc công bố: ngay, sau đóng hoặc giáo viên công bố. Rust `review_attempt` hiện chủ yếu loại `NEVER` sau khi kết thúc. Lịch sử lượt làm hiện trả điểm trực tiếp. Đây là sai khác P0 cần đối chiếu riêng cả endpoint nộp và trang kết quả vì mã PHP cũ cũng có hợp đồng nộp bài trả điểm. |
| Bài tập | Rule PHP yêu cầu phát hành trước khi học sinh nhìn thấy, kiểm tra phạm vi chọn học sinh, hạn, nộp lại và quyền công bố nhận xét. Đã sửa lỗi 500 khi tải danh sách học sinh. Rust có từng phần kiểm tra trong handler nộp/chấm, và Vue thiếu luồng giao, nộp và chấm từ màn hình. Chưa xác nhận tương đương. |
| Nhập đề và học liệu | Test cục bộ xác minh parsing DOCX/XLSX và tải tệp theo HTTP Range. Cần đối chiếu các bản nháp nhập đề, xác nhận đáp án, câu đọc hiểu và thao tác Drive sandbox. |

Điểm kỳ vọng trong test Rust là fixture cục bộ. Phép đối chiếu cùng bộ dữ liệu trên Production vẫn chờ phiên test đã được cấp.

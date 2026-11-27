# Dữ liệu kiểm thử đối chiếu

Phiên giáo viên production hiển thị một lớp có một học sinh, một tài liệu, ba bài tập và ba bài kiểm tra. Mã tham chiếu trong bảng là nhãn của đợt kiểm thử. Rust sinh mã công khai mới. Quan hệ được kiểm tra bằng API và giao diện trong phạm vi từng lượt chạy.

| Tham chiếu | Rust staging | Kiểm chứng |
|---|---|---|
| Giáo viên gốc `T1` | `QA TEACHER`, tài khoản tiền tố `parity_` | Đăng nhập, tạo lớp, duyệt học sinh, giao bài và chấm. |
| Lớp gốc `C1` | `Lớp kiểm thử đối chiếu` | Giữ tham chiếu lớp qua tải lại và qua lần tham gia của học sinh. |
| Học sinh gốc `S1` | `QA STUDENT`, tài khoản tiền tố `parity_` | Danh sách quản lý trả đúng một thành viên học sinh đang hoạt động. Mã công khai khớp phiên học sinh. |
| Tài liệu `R1` | `Tài liệu QA đối chiếu lớp` | Công bố tài liệu vào lớp và đối chiếu mã công khai trên API học liệu của học sinh. |
| Bài tập `A1–A3` | Bài văn bản đã chấm, bài tự luận có tệp đã công bố điểm, bài chưa nộp | Học sinh thấy đúng ba bài trong tài khoản thử nghiệm cô lập. Bài văn bản và tự luận có điểm tổng hợp tương ứng. |
| Bài kiểm tra `Q1–Q3` | Trắc nghiệm đã chấm, câu viết đã chấm, đề nhập từ TXT | Học sinh thấy đúng ba bài trong lớp. Hai lượt làm đầu có điểm và kết quả kiểm chứng. |

Tái tạo qua `node scripts/e2e-parity-smoke.mjs` trên Axum/MySQL staging. Thêm `--comparison` để chạy với tên miền staging `https://connectrust.easycheck.io.vn`. Ca kiểm thử ghi trực tiếp qua điểm vào Rust, dùng mã ngẫu nhiên và giữ bản ghi thử nghiệm có nhãn để đối soát. Tên, nội dung, điểm và tệp đều được tạo cho đợt kiểm thử. Đối chiếu loại trạng thái và thiết lập chi tiết từng bản ghi nguồn vẫn đang mở. Xem [hợp đồng dữ liệu hiện có](data-parity.md).

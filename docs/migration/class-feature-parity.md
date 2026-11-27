# Đối chiếu chức năng lớp học EasyConnect

Kiểm kê ngày 27/11/2026 trên hai lớp được chỉ định bằng phiên giáo viên Edge. Hai lớp có dữ liệu khác nhau. Bảng ghi nhận điểm vào đã quan sát và các chức năng truy vết được từ mã. Kiểm kê màn hình con, phiên học sinh, request/response và ảnh ở đủ năm viewport còn mở.

| Module | Feature | Source | Target | UI | JS | API | Permission | Test | Priority | Status |
|---|---|---|---|---|---|---|---|---|---|---|
| Bảng tin | Đăng văn bản, danh sách và số lượng | `ClassDetail`, `ClassFeedApiController::index/store` | `ClassFeed.vue`, `GET/POST /api/v1/classes/{class}/feed` | Khác | Đúng với văn bản | Có phân trang và số lượng | Giáo viên lớp, học sinh đang hoạt động | Pass staging | P1 | In progress |
| Bảng tin | Sửa, xóa, ghim, ẩn và quyền đăng học sinh | `ClassDetail`, `ClassFeedService` | `ClassFeed.vue`, `PATCH/DELETE .../feed/{post}`, `PATCH .../feed/settings` | Khác | Có menu và xác nhận | Có | Đã kiểm tra quyền tác giả, giáo viên và học sinh | Pass staging | P1 | In progress |
| Bảng tin | Đính kèm, xem trước và tải | `ClassFeedService`, `ClassPostAttachmentController` | Feed Axum và Vue | Thiếu | Thiếu | Thiếu | Chưa kiểm tra | Blocked | P1 | Pending |
| Lộ trình học | Giai đoạn, mục con, tiến độ, đánh giá, sắp thứ tự | `ClassDetail`, `ClassRoadmap*ApiController`, `StudentRoadmap*` | `ClassRoadmap.vue`, `roadmaps/phases.rs` | Khác | Có sửa, hoàn thành và chuyển giai đoạn | Có PATCH và sắp thứ tự | Học sinh bị từ chối sửa | Pass staging cho thao tác đã bổ sung | P1 | In progress |
| Bài giảng | Soạn, chọn từ kho, xuất bản, mở và gỡ | `ClassDetail`, `ContentLibrary`, `LessonAttachmentController` | `ClassMaterials.vue`, `resources/storage.rs` | Thiếu trình soạn đầy đủ | Có chọn từ kho và gỡ | Có POST/DELETE liên kết | Học sinh bị từ chối gỡ | Pass API staging cho liên kết | P1 | In progress |
| Tài liệu | Upload, chọn từ kho, xem online, tải, gỡ | `ClassDetail`, `ResourceDownloadController` | `ClassMaterials.vue`, `resources/storage.rs` | Khác | Có chọn, tìm và gỡ | Có POST/DELETE liên kết, xem và tải tệp cục bộ | Đã kiểm tra mất quyền sau khi gỡ | Pass PDF staging | P1 | In progress |
| Bài tập | Tab danh sách, giao, nộp, chấm và tình hình nộp | `ClassDetail`, `AssignmentManager`, `StudentAssignmentController` | `ClassAssignments.vue`, `TeacherAssignmentsView`, `StudentAssignmentsView` | Có tab, khác màn hình con | Có đường dẫn nộp và chấm | Danh sách theo lớp, tái sử dụng luồng ghi | Đã kiểm tra quyền hiện danh sách | Pass staging cho giao–nộp–chấm | P1 | In progress |
| Kiểm tra | Đề có sẵn, Quick Quiz, từ tệp, tự luận, phổ điểm | `ClassDetail`, `QuizManager`, `EssayAssessments`, `QuizPlayer` | `ClassDetailView`, `examinations`, `assignments` | Thiếu thao tác | Thiếu điểm vào | Một phần | Chưa kiểm tra | Blocked | P1 | Pending |
| Thành viên | Thành viên, lời mời, hàng đợi và quản lý lớp | `ClassDetail`, `ClassPolicy`, `TeacherClassInviteController` | `ClassDetailView`, `classrooms` | Khác | Một phần | Một phần | Chưa kiểm tra | Blocked | P1 | Pending |
| Bảng điểm | Tổng hợp, hiển thị từng cột và điểm thành phần | `GradebookService`, `ClassDetail` | `ClassGradebook.vue`, `GET .../gradebook/details` | Khác về bố cục | Hiển thị cột và phân trang | Có quy đổi hệ 10 theo nguồn | Chỉ giáo viên lớp | Pass staging cho dữ liệu kiểm thử | P0 | In progress |
| Nhận xét | Đợt nhận xét, autosave, lưu tất cả, lịch sử và xuất ảnh | `ClassDetail`, `StudentCommentApiController` | `ClassDetailView`, `classrooms::extra` | Có biểu mẫu sửa, thiếu công cụ kỳ | Lưu đơn lẻ | Cập nhật cùng kỳ, giữ ULID | Học sinh chỉ đọc nhận xét cá nhân | Pass staging cho tạo, sửa, đọc | P1 | In progress |
| Dùng chung | Menu Thêm nội dung, điều hướng, responsive | `ClassDetail`, `class-detail.blade.php` | `ClassDetailView` | Thiếu menu | Thiếu điểm vào | Theo module | Chưa kiểm tra | Blocked | P1 | Pending |

## Phạm vi thay đổi bảng tin

Tác vụ `MODIFY` gồm bổ sung thao tác văn bản qua router `resources` và thành phần Vue của trang lớp. Tái sử dụng bảng `class_posts`, phiên và CSRF hiện tại. Kiểm tra vai trò kết hợp thành viên lớp đang hoạt động, giới hạn workspace giáo viên, chỉ cho tác giả sửa nội dung và chỉ cho giáo viên lớp ghim hoặc ẩn. Học sinh chỉ đọc bài hiện. Phản hồi danh sách tiếp tục có `data` là mảng. Các trường giao diện mới dùng ULID và cờ quyền do máy chủ tính.

Kiểm chứng trên MySQL staging bằng dữ liệu thử. Kiểm tra đọc, sửa, ghim, ẩn, xóa, tải lại và từ chối khi thiếu quyền hoặc ghép bài với lớp khác. Có thể hoàn tác thay đổi mã bằng Git. Bài xóa dùng `deleted_at` hiện hữu. CodeGraph Rust không có chỉ mục và đầu nối không tìm thấy chỉ mục PHP từ đường dẫn máy Windows. Việc đọc mã dùng PowerShell và `rg`.

## Phạm vi thay đổi giai đoạn lộ trình

Tác vụ `MODIFY` đối chiếu `ClassRoadmapService::updateItem`, `toggleComplete` và `reorderItems`. Cập nhật tiêu đề, ngày và ghi chú. Trạng thái hoàn thành lưu người và thời điểm thực hiện. Sắp xếp dùng tập ULID đầy đủ thuộc lớp và thứ tự liên tục, có giao dịch để tránh ghi một phần. Các thao tác dùng cùng phạm vi giáo viên theo lớp và workspace. Bảng tiến độ, đánh giá và công thức phần trăm dùng nghiệp vụ hiện tại.

## Phạm vi thay đổi học liệu

`ClassDetail` của Laravel cho phép chọn từ kho và gỡ liên kết học liệu. Hai loại tài liệu gồm bản ghi `resources` và bài giảng có loại `DOCUMENT`. Rust tái sử dụng điểm vào xuất bản theo từng loại, bổ sung gỡ liên kết theo ULID của lớp và học liệu, lưu nội dung gốc trong kho. Vue phân loại bằng trường `lesson_type` trong API `materials`.

Ca Edge với PDF thật phát hiện phản hồi `private, max-age=300` khiến trình duyệt đọc lại tệp sau khi gỡ liên kết. Tải đầy đủ và tải theo khoảng byte dùng `private, no-store` để lần đọc kế tiếp kiểm tra lại quyền. Ca hồi quy yêu cầu trả `403` cho học sinh sau khi gỡ khỏi lớp.

## Phạm vi thay đổi tab Bài tập

Tác vụ `NEW` trong trang lớp. Danh sách giáo viên kiểm tra vai trò và workspace của lớp, lấy số đã nộp và số người được giao theo nguồn. Danh sách học sinh có bộ lọc ULID lớp trên truy vấn xuất bản hiện có. Các điểm vào nộp và chấm dùng lại màn hình và API hiện có để tránh thay đổi quy tắc hạn nộp, nộp lại và chấm điểm.

## Phạm vi thay đổi bảng điểm

Tác vụ `MODIFY` hiển thị từng bài và điểm tổng hợp theo `GradebookService`. Với đề có nhiều lượt, dùng điểm cao nhất trong các lượt đã kết thúc theo trạng thái nguồn. Trung bình hệ 10 bằng 10 nhân tổng điểm đã chấm chia tổng thang điểm tương ứng, làm tròn hai chữ số thập phân. Bài chưa có điểm không tham gia phép tính. Chỉ đọc dữ liệu đã lưu bằng quyền giáo viên lớp và dùng ULID cho cột và học sinh. API tổng hợp cũ tiếp tục phục vụ các bên gọi hiện hữu.

## Phạm vi thay đổi nhận xét

Tác vụ `INCIDENT` xử lý lỗi khi lưu lần hai cùng kỳ. Laravel cập nhật theo khóa lớp, học sinh và kỳ, trong khi Rust luôn chèn mới và vướng ràng buộc duy nhất. Cập nhật hoặc tạo theo khóa hiện hữu, giữ ULID và xác nhận học sinh đang hoạt động. Vue cho phép chọn bản ghi đã có để sửa và hiển thị lỗi lưu tại biểu mẫu.

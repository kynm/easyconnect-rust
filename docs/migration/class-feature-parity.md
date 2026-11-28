# Đối chiếu chức năng lớp học EasyConnect

Kiểm kê ngày 27/11/2026 trên hai lớp được chỉ định bằng phiên giáo viên Edge. Hai lớp có dữ liệu khác nhau. Bảng ghi nhận điểm vào đã quan sát và các chức năng truy vết được từ mã. Kiểm kê màn hình con, phiên học sinh, request/response và ảnh ở đủ năm viewport còn mở.

| Module | Feature | Source | Target | UI | JS | API | Permission | Test | Priority | Status |
|---|---|---|---|---|---|---|---|---|---|---|
| Bảng tin | Đăng văn bản, danh sách và số lượng | `ClassDetail`, `ClassFeedApiController::index/store` | `ClassFeed.vue`, `GET/POST /api/v1/classes/{class}/feed` | Khác | Đúng với văn bản | Có phân trang và số lượng | Giáo viên lớp, học sinh đang hoạt động | Pass staging | P1 | In progress |
| Bảng tin | Sửa, xóa, ghim, ẩn và quyền đăng học sinh | `ClassDetail`, `ClassFeedService` | `ClassFeed.vue`, `PATCH/DELETE .../feed/{post}`, `PATCH .../feed/settings` | Khác | Có menu và xác nhận | Có | Đã kiểm tra quyền tác giả, giáo viên và học sinh | Pass staging | P1 | In progress |
| Bảng tin | Đính kèm, xem trước và tải | `ClassFeedService`, `ClassPostAttachmentController` | `ClassFeed.vue`, `resources/feed/media.rs`, `google_drive/objects.rs` | Có chọn và xem tệp | Điều phối tải lên và tải xuống | Có lưu Drive và truyền theo khoảng byte | Kiểm tra quyền theo lớp, bài, trạng thái ẩn và tài khoản Drive | Hoãn Kết nối Drive | P1 | In progress |
| Lộ trình học | Giai đoạn, mục con, tiến độ, đánh giá, sắp thứ tự | `ClassDetail`, `ClassRoadmap*ApiController`, `StudentRoadmap*` | `ClassRoadmap.vue`, `RoadmapLinkEditor.vue`, `roadmaps/phases.rs` | Có thu gọn và tay nắm kéo | Có sửa, hoàn thành, chuyển và liên kết giai đoạn | Có PATCH, sắp thứ tự và lựa chọn nội dung được đăng vào lớp | Học sinh bị từ chối sửa | Pass staging cho thao tác đã bổ sung | P1 | In progress |
| Bài giảng | Soạn, chọn từ kho, xuất bản, mở và gỡ | `ClassDetail`, `ContentLibrary`, `LessonAttachmentController` | `ClassMaterials.vue`, `ClassLessonDialog.vue`, `resources/class_lessons.rs` | Có trình soạn Markdown và xem trước | Có tạo, mở, sửa, chọn từ kho và gỡ | Thêm tạo, đọc, sửa và đọc tệp lịch sử | Học sinh chỉ thấy bài đã xuất bản, chủ sở hữu sửa nội dung | Pass API staging cho liên kết. Hoãn kết nối Drive | P1 | In progress |
| Tài liệu | Upload, chọn từ kho, xem online, tải, gỡ | `ClassDetail`, `ResourceDownloadController` | `ClassMaterials.vue`, `resources/storage.rs` | Có hộp thoại tải nhiều tệp | Có tải, chọn, tìm và gỡ | Có API theo lớp để xem và tải tệp cục bộ hoặc Drive | Đã kiểm tra mất quyền sau khi gỡ | Pass PDF staging. Hoãn kết nối Drive | P1 | In progress |
| Bài tập | Tab danh sách, giao, nộp, chấm và tình hình nộp | `ClassDetail`, `AssignmentManager`, `StudentAssignmentController` | `ClassAssignments.vue`, `TeacherAssignmentsView`, `StudentAssignmentsView` | Có tab và hộp thoại quản lý lượt giao | Có sửa, gỡ, nộp và chấm | Danh sách theo lớp, cập nhật và gỡ lượt giao | Kiểm tra quyền lớp và người sở hữu bài tập | Pass staging cho giao–nộp–chấm | P1 | In progress |
| Kiểm tra | Đề có sẵn, Quick Quiz, từ tệp, tự luận, phổ điểm | `ClassDetail`, `QuizManager`, `EssayAssessments`, `QuizPlayer` | `ClassDetailView`, `ClassQuickQuiz.vue`, `TeacherQuizzesView`, `TeacherEssaysView`, `TeacherExamImportView` | Có trình tạo Quick Quiz ba bước | Chọn sẵn lớp, xem trước đề mẫu, mở bài nộp và giữ ngữ cảnh nhập đề | Có tạo Quick Quiz và lọc tự luận theo lớp | Đề mẫu theo quyền giáo viên sở hữu ngân hàng, học sinh vẫn qua quyền làm bài | Kiểm thử staging | P1 | In progress |
| Thành viên | Thành viên, lời mời, hàng đợi và quản lý lớp | `ClassDetail`, `ClassPolicy`, `TeacherClassInviteController` | `ClassInvitationPanel.vue`, `ClassDetailView`, `classrooms` | Có QR và biểu mẫu thiết lập | Có tìm kiếm, lọc, đổi cấu hình và xác nhận đổi mã | Có PATCH lời mời theo lớp | Giới hạn giáo viên theo lớp và workspace | Kiểm thử staging | P1 | In progress |
| Bảng điểm | Tổng hợp, hiển thị từng cột và điểm thành phần | `GradebookService`, `ClassDetail` | `ClassGradebook.vue`, `GET .../gradebook/details` | Khác về bố cục | Hiển thị cột và phân trang | Có quy đổi hệ 10 theo nguồn | Chỉ giáo viên lớp | Pass staging cho dữ liệu kiểm thử | P0 | In progress |
| Nhận xét | Đợt nhận xét, autosave, lưu tất cả, lịch sử và xuất ảnh | `ClassDetail`, `StudentCommentApiController` | `ClassDetailView`, `ClassCommentPeriod.vue`, `classrooms::extra` | Có biểu mẫu đơn lẻ, theo đợt và xem trước ảnh | Có tự lưu, lưu tất cả, lịch sử và xuất PNG | Cập nhật cùng kỳ, giữ ULID. Có API hàng loạt và lịch sử | Học sinh chỉ đọc nhận xét cá nhân | Kiểm thử staging | P1 | In progress |
| Dùng chung | Menu Thêm nội dung, điều hướng, responsive | `ClassDetail`, `class-detail.blade.php` | `ClassDetailView` | Có menu tại lớp | Mở các điểm vào theo loại nội dung | Theo module | Chỉ hiện thao tác cho nhân sự lớp | Kiểm thử staging | P1 | In progress |

## Phạm vi thay đổi bảng tin

Tác vụ `MODIFY` gồm bổ sung thao tác văn bản qua router `resources` và thành phần Vue của trang lớp. Tái sử dụng bảng `class_posts`, phiên và CSRF hiện tại. Kiểm tra vai trò kết hợp thành viên lớp đang hoạt động, giới hạn workspace giáo viên, chỉ cho tác giả sửa nội dung và chỉ cho giáo viên lớp ghim hoặc ẩn. Học sinh chỉ đọc bài hiện. Phản hồi danh sách tiếp tục có `data` là mảng. Các trường giao diện mới dùng ULID và cờ quyền do máy chủ tính.

Kiểm chứng trên MySQL staging bằng dữ liệu thử. Kiểm tra đọc, sửa, ghim, ẩn, xóa, tải lại và từ chối khi thiếu quyền hoặc ghép bài với lớp khác. Có thể hoàn tác thay đổi mã bằng Git. Bài xóa dùng `deleted_at` hiện hữu. CodeGraph Rust không có chỉ mục và đầu nối không tìm thấy chỉ mục PHP từ đường dẫn máy Windows. Việc đọc mã dùng PowerShell và `rg`.

Tệp bảng tin giới hạn năm tệp, tối đa 50 MiB mỗi tệp. Máy chủ xác thực loại tệp bằng nội dung, kiểm tra mã độc trước khi ghi vào Drive hệ thống và giữ đúng tài khoản Drive đối với tệp cá nhân. Dữ liệu xem và tải đi qua quyền bài viết. Tác vụ dọn Drive bắt đầu sau khi bài bị xóa trong cơ sở dữ liệu. Lỗi dọn giữ lại metadata để đối soát. Kiểm thử kết nối Drive theo hai loại tài khoản được hoãn theo yêu cầu.

## Phạm vi thay đổi giai đoạn lộ trình

Tác vụ `MODIFY` đối chiếu `ClassRoadmapService::updateItem`, `toggleComplete` và `reorderItems`. Cập nhật tiêu đề, ngày và ghi chú. Trạng thái hoàn thành lưu người và thời điểm thực hiện. Sắp xếp dùng tập ULID đầy đủ thuộc lớp và thứ tự liên tục, có giao dịch để tránh ghi một phần. Các thao tác dùng cùng phạm vi giáo viên theo lớp và workspace. Bảng tiến độ, đánh giá và công thức phần trăm dùng nghiệp vụ hiện tại.

Mục con hỗ trợ cập nhật nội dung, ẩn và hiện, đổi học sinh được giao, nhân bản và sắp xếp. Bản sao mang nội dung, liên kết và danh sách được giao. Đánh giá bản sao bắt đầu ở trạng thái chưa đánh giá. Đổi danh sách giữ bản ghi và lịch sử đánh giá hiện hữu.

Liên kết mục con lưu theo bản phát hành hoặc bài kiểm tra của đúng lớp. API ghi dùng ULID để tra cứu và không chuyển khóa số ra ngoài. Giáo viên có thể kéo giai đoạn hoặc mục con. Các nút chuyển vị trí vẫn phục vụ bàn phím và màn hình cảm ứng.

Xóa mục hoặc giai đoạn yêu cầu xác nhận. Dữ liệu đánh giá liên quan được xóa theo khóa ngoại hiện hữu. Các mục còn lại được đánh lại thứ tự trong cùng giao dịch.

Ma trận theo giai đoạn hiển thị mục đã giao, trạng thái, điểm, nhận xét và tiến độ của học sinh đang hoạt động. Đánh giá hàng loạt chạy trong một giao dịch. Khi chưa chọn ghi đè, máy chủ giữ điểm và nhận xét đã có. Chỉ nhân sự lớp được mở ma trận hoặc ghi đánh giá.

## Phạm vi thay đổi học liệu

`ClassDetail` của Laravel cho phép chọn từ kho và gỡ liên kết học liệu. Hai loại tài liệu gồm bản ghi `resources` và bài giảng có loại `DOCUMENT`. Rust tái sử dụng điểm vào xuất bản theo từng loại, bổ sung gỡ liên kết theo ULID của lớp và học liệu, lưu nội dung gốc trong kho. Vue phân loại bằng trường `lesson_type` trong API `materials`.

Trình soạn ở trang lớp Laravel lưu Markdown vào `lessons.blocks`. Rust thêm tạo, mở và sửa bài giảng theo lớp, lưu nháp, xem trước Markdown đã làm sạch, và hiển thị video từ liên kết. API chi tiết chỉ trả nội dung công khai theo quyền và giữ các block ngoài nội dung khi lưu. Giáo viên tải nhiều tài liệu từ menu chung qua API lưu trữ có kiểm tra của Rust. Luồng tải lưu bước đã thành công để tránh tạo thêm bản ghi khi thử lại.

Chủ tài liệu có thể sửa tiêu đề, chủ đề và mô tả trong tab Tài liệu. Danh sách hiện thông tin định dạng, dung lượng và ngày phát hành.

Trình soạn bài giảng hỗ trợ tải tệp vào kho giáo viên hiện có và lưu liên kết theo ULID. API chỉ nhận tệp sẵn sàng, cùng chủ sở hữu và workspace. Học sinh mở hoặc tải qua quyền xem bài giảng đã xuất bản. Gỡ liên kết tệp mới thu hồi quyền qua bài giảng. Các block tệp Drive lịch sử tiếp tục được đọc qua luồng cũ.

Ca Edge với PDF thật phát hiện phản hồi `private, max-age=300` khiến trình duyệt đọc lại tệp sau khi gỡ liên kết. Tải đầy đủ và tải theo khoảng byte dùng `private, no-store` để lần đọc kế tiếp kiểm tra lại quyền. Ca hồi quy yêu cầu trả `403` cho học sinh sau khi gỡ khỏi lớp.

## Phạm vi thay đổi tab Bài tập

Tác vụ `NEW` trong trang lớp. Danh sách giáo viên kiểm tra vai trò và workspace của lớp, lấy số đã nộp và số người được giao theo nguồn. Danh sách học sinh có bộ lọc ULID lớp trên truy vấn xuất bản hiện có. Các điểm vào nộp và chấm dùng lại màn hình và API hiện có để tránh thay đổi quy tắc hạn nộp, nộp lại và chấm điểm.

Tác vụ `MODIFY` cho phép giáo viên có quyền sửa bài tập và thiết lập lượt giao cùng lúc. Cập nhật dùng giao dịch, bảo toàn lượt giao và từ chối thang điểm thấp hơn điểm đã chấm. Gỡ lượt giao thực hiện đúng quan hệ xóa của Laravel, có bước xác nhận giải thích việc xóa bài nộp và điểm của lượt đó.

Giáo viên có thể đính kèm tệp đề khi tạo bài, rồi thêm, thay hoặc gỡ toàn bộ tệp đề khi sửa bài đã giao. Bài nộp và điểm đã lưu được giữ nguyên. Học sinh chỉ tải tệp qua lượt giao mà mình được phép xem. Tệp đề và tệp bài giảng mới dùng kho giáo viên cục bộ. Giáo viên sở hữu bài giảng có thể gỡ liên kết của cả tệp mới và tệp lịch sử.

Tác vụ `MODIFY` cho tab Kiểm tra bổ sung danh sách tự luận của đúng lớp vào tab giáo viên và giữ lớp đã chọn khi giao đề, nhập đề hoặc tạo tự luận. API lọc tự luận là tùy chọn và dùng quyền giáo viên của route hiện hữu. Luồng ghi tiếp tục qua API khảo thí hiện tại.

Tác vụ `NEW` cho Quick Quiz bổ sung chọn nhiều ngân hàng, thiết lập và xác nhận có đề mẫu. Máy chủ kiểm tra số câu khả thi mà vẫn giữ trọn đoạn đọc, chấm theo tổng điểm 10 với điểm từng câu làm tròn hai chữ số như Laravel, và tái sử dụng lượt làm cùng hạn nộp do máy chủ quyết định. Lựa chọn giữ câu lấy mã gốc của lượt trước rồi tạo snapshot cho lượt mới. Điểm và đáp án của đề mới chỉ được công bố sau khi đóng. UI và API tạo đề đặt giới hạn 500 câu mỗi bài.

Bù giờ và lượt làm ở tab Kiểm tra dùng cấu hình gốc của đợt giao để tính phần cộng thêm. Người sở hữu đề phải có quyền quản lý lớp trong workspace đang chọn. Máy chủ chỉ nhận học sinh đang thuộc lớp. Thay đổi cấu hình không tính lại hạn của lượt đang làm.

## Phạm vi thay đổi bảng điểm

Tác vụ `MODIFY` hiển thị từng bài và điểm tổng hợp theo `GradebookService`. Với đề có nhiều lượt, dùng điểm cao nhất trong các lượt đã kết thúc theo trạng thái nguồn. Trung bình hệ 10 bằng 10 nhân tổng điểm đã chấm chia tổng thang điểm tương ứng, làm tròn hai chữ số thập phân. Bài chưa có điểm không tham gia phép tính. Chỉ đọc dữ liệu đã lưu bằng quyền giáo viên lớp và dùng ULID cho cột và học sinh. API tổng hợp cũ tiếp tục phục vụ các bên gọi hiện hữu.

## Phạm vi thay đổi lịch lớp

Giáo viên mở lịch từ đầu trang lớp, thêm hoặc gỡ buổi học định kỳ, điền phòng và ghi chú. Máy chủ kiểm tra giờ kết thúc sau giờ bắt đầu và từ chối buổi định kỳ chồng giờ trong cùng ngày. Học sinh đang học chỉ được đọc lịch. Lưu lịch hằng tuần tác động đến buổi định kỳ đang hoạt động. Lịch theo ngày cụ thể và lịch đã ngừng giữ theo bản ghi hiện hữu.

## Phạm vi thay đổi nhân sự và ảnh bìa

Người phụ trách chính thêm đồng giáo viên hoặc trợ giảng theo email và chỉ quản lý người có hồ sơ giáo viên đang hoạt động. Chuyển phụ trách cập nhật hai vai trò trong cùng giao dịch, kiểm tra hạn mức lớp hoạt động của người nhận và cập nhật bộ đếm. Gỡ khỏi lớp thu hồi tư cách nhân sự lớp. Điều kiện người phụ trách chính là giới hạn của bản Rust cho thao tác cấp quyền và chuyển người phụ trách.

Ảnh bìa hỗ trợ định dạng JPEG, PNG và WebP tối đa 5 MiB, chọn vị trí và thu phóng, mã hóa lại thành JPEG 1200 × 320. Học sinh đọc ảnh qua quyền xem lớp. Ảnh cũ lưu bằng Drive được tra cứu theo kho lịch sử. Tải ảnh mới dùng kho cục bộ của ứng dụng.

## Phạm vi thay đổi nhận xét

Tác vụ `INCIDENT` xử lý lỗi khi lưu lần hai cùng kỳ. Laravel cập nhật theo khóa lớp, học sinh và kỳ, trong khi Rust luôn chèn mới và vướng ràng buộc duy nhất. Cập nhật hoặc tạo theo khóa hiện hữu, giữ ULID và xác nhận học sinh đang hoạt động. Vue cho phép chọn bản ghi đã có để sửa và hiển thị lỗi lưu tại biểu mẫu.

Giáo viên mở nhận xét theo đợt để chọn kỳ, sửa nhiều dòng và xem lịch sử của từng học sinh. Tự lưu gộp các dòng đã đổi sau khi ngừng nhập. Lưu tất cả dùng cùng API theo lớp. API hàng loạt xử lý trong giao dịch và chỉ ghi cho học sinh còn hoạt động trong lớp. Ảnh PNG cá nhân hoặc cả lớp được tạo trong trình duyệt. Bản toàn lớp phân trang theo số học sinh và độ dài nhận xét.
Giáo viên có thể dùng lại nội dung từ một nhận xét trong lịch sử cho kỳ đang mở. Lưu nhận xét riêng tạo thông báo cho đúng học sinh và dẫn đến tab Nhận xét. Thông báo không chứa nội dung nhận xét, và ghi lại liên tiếp trong 10 giây chỉ tạo một thông báo. Lưu theo đợt giữ cách xử lý không gửi thông báo của Laravel.

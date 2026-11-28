# Báo cáo đồng bộ chức năng lớp học EasyConnect Rust

## Phạm vi và mức nghiệm thu

Đã đối chiếu chín tab của lớp Laravel bằng phiên giáo viên Edge, mã nguồn và schema. Hai lớp dùng để đối chiếu có dữ liệu khác nhau. Bảng kiểm kê ghi 12 nhóm chức năng, trong đó Rust ban đầu có điểm vào hoặc một phần nghiệp vụ ở 10 nhóm. Hai nhóm bảng tin thiếu thao tác quản trị và tệp đính kèm. Tổng số thao tác độc lập của Laravel và số đã có đầy đủ trong Rust còn chờ kiểm kê các màn hình con, phiên học sinh và các trạng thái dữ liệu.

Các nhóm còn việc P1 và các phép so sánh trực quan còn mở. Báo cáo này ghi nhận bản thay đổi mã và bằng chứng staging. Trạng thái nghiệm thu toàn diện đang mở.

## Sai lệch ban đầu và thay đổi đã thực hiện

| Khu vực | Sai lệch ban đầu | Thay đổi |
|---|---|---|
| Bảng tin | Chỉ đăng văn bản và đọc danh sách cơ bản | Thêm sửa, xóa, ghim, ẩn, quyền đăng của học sinh, phân trang và số lượng. Bổ sung luồng tải, xem và tải xuống tệp qua Drive hệ thống hoặc Drive cá nhân của giáo viên. |
| Lộ trình | Thiếu chỉnh sửa, hoàn thành và sắp thứ tự giai đoạn | Thêm thao tác giai đoạn. Thêm thu gọn, kéo sắp thứ tự, sửa, ẩn, hiện, đổi người được giao, nhân bản, xóa và liên kết học liệu cho mục con. |
| Bài giảng | Thiếu trình soạn tại lớp và liên kết trực tiếp | Thêm soạn và xem trước Markdown, video, trạng thái nháp hoặc xuất bản, chọn từ kho, gỡ khỏi lớp và đọc tệp bài giảng lịch sử. |
| Tài liệu | Thiếu thao tác ngay tại lớp và kiểm tra lại quyền khi tệp được lưu trong cache | Thêm tải nhiều tệp, chọn từ kho, sửa tên và chủ đề, gỡ, xem PDF và tải theo phạm vi lớp. Đọc bản ghi Drive lịch sử qua liên kết bảo vệ. |
| Bài tập | Thiếu tab trong lớp | Thêm tab hai vai trò, tiến độ nộp, trạng thái và đường dẫn giao, nộp và chấm. Giáo viên có quyền có thể sửa nội dung, thời hạn, đối tượng nhận và gỡ lượt giao ngay trong lớp. |
| Kiểm tra | Luồng nhập đề, giao đề và tự luận mất ngữ cảnh lớp. Thiếu Quick Quiz | Giữ lớp đã chọn qua các màn hình, lọc tự luận và mở trực tiếp danh sách bài nộp. Thêm Quick Quiz theo ngân hàng, đề mẫu, chính sách công bố và hai lựa chọn rút câu ở lượt sau. |
| Thành viên và lịch | Quản lý lời mời, lọc danh sách và lịch học còn thiếu | Thêm trạng thái, mã QR, cập nhật giới hạn và hết hạn, thu hồi và tạo mã mới có xác nhận, tìm kiếm và đếm thành viên đang hoạt động. Giáo viên sửa lịch hằng tuần, học sinh xem lịch lớp. |
| Bảng điểm | Thiếu điểm chi tiết theo cột và cách quy đổi như Laravel | Hiển thị từng cột bài kiểm tra hoặc bài tập, lấy điểm cao nhất trong các lượt đã kết thúc và quy đổi hệ 10 theo tổng thang điểm có điểm. |
| Nhận xét | Lưu lại cùng kỳ gặp ràng buộc duy nhất. Thiếu màn hình theo đợt | Cập nhật bản ghi theo lớp, học sinh và kỳ. Thêm tự lưu, lưu hàng loạt, lịch sử và xuất PNG cá nhân hoặc cả lớp. Giữ ULID và quyền đọc cá nhân của học sinh. |
| Dùng chung | Điểm vào tạo nội dung rời rạc | Thêm menu tạo nhanh tại lớp, gom các điểm vào theo nghiệp vụ hiện có và tải trang lớp theo route. |

## API và giao diện

Các đường dẫn trong bảng viết tương đối từ `/api/v1`. `{class}`, `{post}`, `{lesson}`, `{resource}` và các giá trị nhận dạng bản ghi trên URL dùng ULID.

| API | Thay đổi |
|---|---|
| `GET/POST /classes/{class}/feed` | Danh sách, quyền và phân trang. Tạo văn bản JSON hoặc tạo bài có tệp multipart. |
| `PATCH/DELETE /classes/{class}/feed/{post}`, `PATCH /classes/{class}/feed/settings` | Sửa, kiểm duyệt, xóa và điều chỉnh quyền đăng của học sinh. |
| `GET /classes/{class}/posts/{post}/attachments/{attachment}/{action}` | Xem hoặc tải tệp qua xác thực lớp. |
| `/classes/{class}/roadmap/*`, `GET /classes/{class}/roadmap/link-options` | Cập nhật, hoàn thành, sắp thứ tự giai đoạn và quản lý mục con, gồm liên kết tới nội dung đã phát hành trong cùng lớp. |
| `POST /classes/{class}/lessons`, `GET/PATCH /classes/{class}/lessons/{lesson}` | Tạo, mở và cập nhật bài giảng. |
| `GET /classes/{class}/lessons/{lesson}/attachments/{index}` | Đọc tệp tại vị trí trong các block đã lưu. |
| `GET /classes/{class}/materials`, `POST/DELETE /classes/{class}/{kind}/{id}/publish` | Liệt kê, thêm và gỡ học liệu. |
| `GET /classes/{class}/resources/{resource}/file` | Xem hoặc tải tệp tài liệu đã phát hành trong lớp. |
| `PATCH /classes/{class}/resources/{resource}` | Sửa tiêu đề, chủ đề và mô tả tài liệu đã thêm vào lớp. |
| `GET /classes/{class}/assignments`, `GET /learning/assignments?class_public_id=…` | Bài tập của giáo viên hoặc học sinh theo lớp. |
| `PATCH/DELETE /classes/{class}/assignments/{publication}` | Sửa hoặc gỡ lượt giao. Lượt gỡ dùng quan hệ xóa hiện có của cơ sở dữ liệu. |
| `GET /essay-assessments?class_public_id=…` | Lọc bài tự luận theo lớp. |
| `GET /classes/{class}/quick-quizzes/banks`, `POST /classes/{class}/quick-quizzes/preview`, `POST /classes/{class}/quick-quizzes` | Chọn ngân hàng, tạo đề mẫu và giao bài kiểm tra nhanh. |
| `GET/PATCH /classes/{class}/invite`, `POST /classes/{class}/invite/{restore,regenerate}` | Xem và điều chỉnh lời mời. |
| `GET/PATCH /classes/{class}/schedules` | Đọc lịch và thay lịch hằng tuần trong giao dịch. Từ chối buổi trùng giờ hoặc thao tác ghi của học sinh. |
| `GET /classes/{class}/gradebook/details` | Bảng điểm từng cột và quy đổi hệ 10. |
| `POST /classes/{class}/comments`, `POST /classes/{class}/comments/bulk`, `GET /classes/{class}/comments/history/{student}` | Lưu mới, cập nhật cùng kỳ, lưu theo đợt và xem lịch sử theo học sinh. |

Giao diện chính thay đổi ở `ClassDetailView.vue`, `ClassFeed.vue`, `ClassRoadmap.vue`, `RoadmapLinkEditor.vue`, `ClassMaterials.vue`, `ClassLessonDialog.vue`, `ClassAssignments.vue`, `ClassQuickQuiz.vue`, `ClassGradebook.vue`, `ClassInvitationPanel.vue`, `ClassCommentPeriod.vue` và `ClassSchedulePanel.vue`. Điều hướng liên quan nằm ở các view bài tập, đề kiểm tra, nhập đề và bài tự luận. CSS theo lớp tiện ích của dự án, gồm nút 44 px, danh sách xếp dọc khi thiếu chiều rộng, hộp thoại có cuộn và vùng chấm điểm rộng theo nội dung.

## Kết quả kiểm thử và giao diện

| Kiểm tra | Kết quả đã ghi nhận |
|---|---|
| Rust | `cargo fmt --all -- --check`, Clippy với `-D warnings`, 23 unit test, 5 integration test với MySQL staging và build backend đều qua. Các ca mở rộng bao gồm từ chối lịch trùng giờ, quyền học sinh, nhóm câu hỏi, giữ bộ câu ở lượt sau và thứ tự lộ trình sau khi xóa. |
| Vue | Kiểm tra kiểu, 2 bài Vitest và build đều qua. |
| Puppeteer Edge staging | Luồng giáo viên và học sinh đã qua, gồm lịch tuần, giao–nộp–chấm, sửa và gỡ lượt giao, tự luận, quiz thường và Quick Quiz ba bước, điểm, nhận xét theo đợt, xuất PNG, bài giảng Markdown và tài liệu PDF. PDF Chromium thật trả 206 khi xem và 200 khi tải. Sau khi gỡ liên kết, endpoint theo lớp trả 404 và endpoint theo tệp trả 403. Bộ chạy không ghi nhận API 5xx hoặc ngoại lệ JavaScript trên luồng đã chạy. |
| Playwright staging | 45 lượt mở tab trên 375, 390, 430, 768 và 1366 px. Có 15 ảnh staging. Kiểm tra mã QR và đổi giới hạn lời mời mà không đổi liên kết. |
| Đối chiếu trực tiếp | Hai trang đích và nguồn đã mở trong phiên giáo viên. Ở 375 px, tab nguồn có vùng chạm 44 px và trang không tràn ngang. CDP timeout khi tiếp tục đo các viewport khác. Ngày 28/11, lần thử mới không mở được tab do timeout ở `Emulation.setFocusEmulationEnabled`. |
| Kết nối Google Drive thật | Hoãn theo yêu cầu. Chưa xác minh gọi Drive, cấp quyền, xem, tải và xóa tệp ở hai loại tài khoản bằng môi trường thử nghiệm có dữ liệu đại diện. |

Dấu vết kiểm thử nằm ở `target/migration-qa/playwright-classroom` và `target/migration-qa/sample-class/local`. Các bài kiểm thử ghi chỉ chạy trên staging cục bộ. Bản mã chưa được triển khai production.

## Hạng mục còn mở

- Đối chiếu nhập ngân hàng câu hỏi, bộ thống kê và các màn hình quản trị đề ngoài trang lớp.
- Đối chiếu nghiệp vụ kho học liệu ngoài trang lớp. Tệp mới của bài giảng, đề bài tập và ảnh bìa dùng kho cục bộ. Luồng ghi các loại tệp này trực tiếp lên Drive còn mở.
- Kiểm chứng các bài có tệp hoặc bị ẩn trên lớp đại diện khi mở lại kiểm thử Drive. Kiểm kê mã nguồn Laravel cho thấy bảng tin có các route xem, đăng, sửa, ghim, ẩn và xóa bài. Các route nhận xét hiện hữu thuộc nhận xét học sinh theo kỳ.
- Hoàn tất kiểm kê màn hình con, phiên học sinh trên hệ thống đã triển khai và so sánh ảnh nguồn/đích ở đủ năm viewport.
- Kiểm chứng Drive hệ thống và Drive cá nhân bằng dữ liệu staging sau khi mở lại phạm vi kiểm thử chức năng Drive.

## Đợt bổ sung sau nghiệm thu staging đầu tiên

| Hạng mục | API và hành vi |
|---|---|
| Bù giờ | `GET/POST /quiz-assignments/{assignment}/overrides` kiểm tra quyền sở hữu đề, quyền quản lý lớp và học sinh đang hoạt động trong lớp. Lượt đã bắt đầu giữ hạn máy chủ đã ghi. |
| Lộ trình | `GET /classes/{class}/roadmap/{phase}/matrix` hiển thị ma trận. `POST /classes/{class}/roadmap/sub-items/{item}/evaluate-batch` công bố trong một giao dịch và giữ điểm hoặc nhận xét đã có khi chưa chọn ghi đè. |
| Bài giảng | `POST/PATCH` bài giảng nhận ULID tệp đã tải vào kho giáo viên. Giáo viên sở hữu bài có thể gỡ liên kết của tệp mới và tệp lịch sử. `GET /classes/{class}/lessons/{lesson}/attachments/files/{file}` kiểm tra liên kết và quyền đọc. |
| Tệp đề bài tập | `POST /assignments` nhận ULID tệp đề. `PATCH /classes/{class}/assignments/{publication}` thêm, thay hoặc gỡ tệp đề trong cùng giao dịch cập nhật bài tập. `GET /assignment-publications/{publication}/files/{index}` kiểm tra quyền trên lượt giao trước khi đọc tệp mới hoặc tra bản ghi lịch sử. |
| Nhận xét | Lưu riêng tạo thông báo cho học sinh hiện thuộc lớp, dẫn đến tab Nhận xét và không chép nội dung nhận xét vào thông báo. Màn hình theo đợt có thao tác dùng lại nội dung từ lịch sử. |
| Nhân sự | `POST /classes/{class}/teaching-staff`, `PATCH/DELETE /classes/{class}/teaching-staff/{teacher}` và `POST /classes/{class}/teaching-staff/{teacher}/primary`. Chỉ người phụ trách chính được thêm, đổi, gỡ và chuyển phụ trách. Người nhận đã có hồ sơ giáo viên hoạt động. Hệ thống kiểm tra hạn mức lớp khi chuyển phụ trách. |
| Ảnh bìa | `GET/POST/DELETE /classes/{class}/cover` phục vụ ảnh theo quyền lớp. Giáo viên xem trước, chỉnh vị trí và thu phóng. Máy chủ giới hạn 5 MiB và mã hóa lại thành JPEG 1200 × 320. |

## Mốc Git

- Mốc trước thay đổi `77c1e9830a1b035af18d6a0f465e65a1c4d3a880`.
- Bản chuyển chức năng nền `a8c3827538db9ed60d513cf281e1683a7e50cbbb`.
- Bản học liệu, Drive, lời mời và nhận xét `d4d9d0ea2dce730c46215da691543159dc2f7be3`.
- Bản Quick Quiz, lịch học, lộ trình và thao tác trên tài liệu hoặc lượt giao `7030a2ecda096e71de834a363beba21c46d2f4ad`.

## Danh sách tệp thay đổi

Từ mốc trước thay đổi, công việc đồng bộ cập nhật 53 tệp trong Git.

```text
.env.example
backend/Cargo.toml
backend/src/app.rs
backend/src/config/mod.rs
backend/src/integrations/google_drive/mod.rs
backend/src/integrations/google_drive/objects.rs
backend/src/integrations/google_drive/sync.rs
backend/src/modules/assignments/essays.rs
backend/src/modules/assignments/file_validation.rs
backend/src/modules/assignments/mod.rs
backend/src/modules/assignments/publications.rs
backend/src/modules/classrooms/extra.rs
backend/src/modules/classrooms/mod.rs
backend/src/modules/classrooms/schedules.rs
backend/src/modules/examinations/mod.rs
backend/src/modules/examinations/quick.rs
backend/src/modules/question_bank/mod.rs
backend/src/modules/resources/class_lessons.rs
backend/src/modules/resources/feed.rs
backend/src/modules/resources/feed/media.rs
backend/src/modules/resources/mod.rs
backend/src/modules/resources/storage.rs
backend/src/modules/roadmaps/gradebook.rs
backend/src/modules/roadmaps/mod.rs
backend/src/modules/roadmaps/phases.rs
backend/src/modules/roadmaps/sub_items.rs
backend/tests/integration_staging.rs
Cargo.lock
docs/migration/class-feature-parity.md
docs/migration/class-parity-final-report.md
frontend/package-lock.json
frontend/package.json
frontend/src/components/ClassAssignments.vue
frontend/src/components/ClassCommentPeriod.vue
frontend/src/components/ClassFeed.vue
frontend/src/components/ClassGradebook.vue
frontend/src/components/ClassInvitationPanel.vue
frontend/src/components/ClassLessonDialog.vue
frontend/src/components/ClassMaterials.vue
frontend/src/components/ClassQuickQuiz.vue
frontend/src/components/ClassRoadmap.vue
frontend/src/components/ClassSchedulePanel.vue
frontend/src/components/RoadmapLinkEditor.vue
frontend/src/router/index.ts
frontend/src/services/commentImages.ts
frontend/src/views/ClassDetailView.vue
frontend/src/views/StudentAssignmentsView.vue
frontend/src/views/TeacherAssignmentsView.vue
frontend/src/views/TeacherEssaysView.vue
frontend/src/views/TeacherExamImportView.vue
frontend/src/views/TeacherQuizzesView.vue
frontend/tests/classroom-playwright.mjs
scripts/e2e-parity-smoke.mjs
```

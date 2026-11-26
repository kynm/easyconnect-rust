# Bản đồ route Laravel → Vue/Axum

Nguồn Laravel là `php artisan route:list --json` tại `e52d808`. Nguồn Rust ban đầu là khai báo trong `backend/src` và `frontend/src/router/index.ts` tại `1c799eb`. Một dòng đếm theo một mục đăng ký Laravel. Các phương thức dùng chung mục được viết chung. Đối chiếu tĩnh chuẩn hóa tên tham số đường dẫn. Trạng thái khớp đường dẫn chỉ xác nhận có khai báo. Ứng viên là một số ánh xạ đã nhận diện khi đường dẫn đổi. Cần truy vết riêng các hành động Livewire và xác minh method, dữ liệu, quyền, hành vi cho từng mục.

- Chưa có đối chiếu — 118
- Hạ tầng Laravel — 12
- Khớp đường dẫn Axum — 53
- Khớp đường dẫn Vue — 55
- Loại theo phạm vi — 10
- Ứng viên API/Rust — 8
- Ứng viên giao diện — 2

## Cập nhật sau đường cơ sở

- `GET /reset-password/{token}` có màn hình Vue mới. Cuộc gọi đặt lại dùng endpoint `POST /api/v1/auth/reset-password`. Chưa kiểm thử giao thư trong môi trường đối chứng.
- Áp dụng hai cập nhật này vào đường cơ sở cho kết quả 109 mục khớp đường dẫn, 11 mục ánh xạ qua đường dẫn khác và 116 mục chưa xác định ánh xạ. Mười hai mục hạ tầng và mười mục ngoài phạm vi được giữ trong kiểm kê.
- Các route quảng bá, FAQ, bảng giá, hướng dẫn, lớp và tài khoản được thay View hoặc đổi sang tải theo route. Đường dẫn của các route này vẫn theo bảng.

## 258 mục Laravel

| Laravel | Controller / Livewire | Vue / Axum | Middleware Laravel | Trạng thái |
|---|---|---|---|---|
| GET/HEAD `/` | `App\Http\Controllers\PublicPageController@home` | `/` · `HomeView` | web | Khớp đường dẫn Vue |
| POST `/account/credentials` | `App\Http\Controllers\Auth\AccountSecurityController@credentials` | — | web, Authenticate, EnsureUserIsActive, Illuminate\Routing\Middleware\ThrottleRequests:5,1 | Chưa có đối chiếu |
| POST `/account/email` | `App\Http\Controllers\Auth\AccountSecurityController@email` | — | web, Authenticate, EnsureUserIsActive, Illuminate\Routing\Middleware\ThrottleRequests:5,1 | Chưa có đối chiếu |
| POST `/account/email/resend` | `App\Http\Controllers\Auth\AccountSecurityController@resend` | — | web, Authenticate, EnsureUserIsActive, Illuminate\Routing\Middleware\ThrottleRequests:3,1 | Chưa có đối chiếu |
| GET/HEAD `/account/email/verify/{publicId}/{hash}` | `App\Http\Controllers\Auth\AccountSecurityController@verify` | — | web, Authenticate, EnsureUserIsActive, Illuminate\Routing\Middleware\ValidateSignature, Illuminate\Routing\Middleware\ThrottleRequests:10,1 | Chưa có đối chiếu |
| POST `/account/google` | `App\Http\Controllers\Auth\AccountSecurityController@google` | — | web, Authenticate, EnsureUserIsActive, Illuminate\Routing\Middleware\ThrottleRequests:5,1 | Chưa có đối chiếu |
| POST `/account/google/confirm` | `App\Http\Controllers\Auth\AccountSecurityController@reauthenticate` | — | web, Authenticate, EnsureUserIsActive, Illuminate\Routing\Middleware\ThrottleRequests:5,1 | Chưa có đối chiếu |
| POST `/account/google/unlink` | `App\Http\Controllers\Auth\AccountSecurityController@unlink` | — | web, Authenticate, EnsureUserIsActive, Illuminate\Routing\Middleware\ThrottleRequests:5,1 | Chưa có đối chiếu |
| POST `/account/recovery-code` | `App\Http\Controllers\Auth\AccountSecurityController@recoveryCode` | — | web, Authenticate, EnsureUserIsActive, Illuminate\Routing\Middleware\ThrottleRequests:3,1 | Chưa có đối chiếu |
| GET/HEAD `/account/security` | `App\Http\Controllers\Auth\AccountSecurityController@index` | `/account/security` · `AccountSecurityView` | web, Authenticate, EnsureUserIsActive | Khớp đường dẫn Vue |
| GET/HEAD `/admin` | `Closure` | — | web, EnsureUserIsAdmin | Chưa có đối chiếu |
| GET/HEAD `/admin/administrators` | `App\Livewire\Admin\AdminList` | `/admin/administrators` · `AdminPortalView` | web, EnsureUserIsAdmin | Khớp đường dẫn Vue |
| GET/HEAD `/admin/analytics` | `App\Livewire\Admin\GrowthAnalytics` | `/admin/analytics` · `AdminPortalView` | web, EnsureUserIsAdmin | Khớp đường dẫn Vue |
| GET/HEAD `/admin/audit-logs` | `App\Livewire\Admin\AuditLogList` | `/admin/audit-logs` · `AdminPortalView` | web, EnsureUserIsAdmin | Khớp đường dẫn Vue |
| GET/HEAD `/admin/auth/google` | `App\Http\Controllers\Admin\AdminAuthController@redirectToGoogle` | — | web | Chưa có đối chiếu |
| GET/HEAD `/admin/auth/google/callback` | `App\Http\Controllers\Admin\AdminAuthController@handleGoogleCallback` | — | web | Chưa có đối chiếu |
| GET/HEAD `/admin/dashboard` | `App\Livewire\Admin\Dashboard` | `/admin/dashboard` · `AdminDashboardView` | web, EnsureUserIsAdmin | Khớp đường dẫn Vue |
| GET/HEAD `/admin/export/payments` | `App\Http\Controllers\Admin\AdminExportController@exportPayments` | — | web, EnsureUserIsAdmin | Chưa có đối chiếu |
| GET/HEAD `/admin/export/revenue` | `App\Http\Controllers\Admin\AdminExportController@exportRevenue` | — | web, EnsureUserIsAdmin | Chưa có đối chiếu |
| GET/HEAD `/admin/export/subscriptions` | `App\Http\Controllers\Admin\AdminExportController@exportSubscriptions` | — | web, EnsureUserIsAdmin | Chưa có đối chiếu |
| GET/HEAD `/admin/export/teachers` | `App\Http\Controllers\Admin\AdminExportController@exportTeachers` | — | web, EnsureUserIsAdmin | Chưa có đối chiếu |
| GET/HEAD `/admin/login` | `App\Http\Controllers\Admin\AdminAuthController@showLogin` | `/admin/login` · `AdminLoginView` | web | Khớp đường dẫn Vue |
| POST `/admin/login` | `App\Http\Controllers\Admin\AdminAuthController@login` | `/api/v1/admin/login` · `admin_login` | web | Ứng viên API/Rust |
| POST `/admin/logout` | `App\Http\Controllers\Admin\AdminAuthController@logout` | — | web | Chưa có đối chiếu |
| GET/HEAD `/admin/notifications` | `App\Livewire\Admin\NotificationManager` | `/admin/notifications` · `AdminPortalView` | web, EnsureUserIsAdmin | Khớp đường dẫn Vue |
| GET/HEAD `/admin/orders` | `App\Livewire\Admin\OrderList` | `/admin/orders` · `AdminPortalView` | web, EnsureUserIsAdmin | Khớp đường dẫn Vue |
| GET/HEAD `/admin/payments` | `App\Livewire\Admin\PaymentList` | `/admin/payments` · `AdminPortalView` | web, EnsureUserIsAdmin | Khớp đường dẫn Vue |
| GET/HEAD `/admin/plans` | `App\Livewire\Admin\PlanList` | `/admin/plans` · `AdminPortalView` | web, EnsureUserIsAdmin | Khớp đường dẫn Vue |
| GET/HEAD `/admin/revenue` | `App\Livewire\Admin\RevenueReport` | `/admin/revenue` · `AdminPortalView` | web, EnsureUserIsAdmin | Khớp đường dẫn Vue |
| GET/HEAD `/admin/subscriptions` | `App\Livewire\Admin\SubscriptionList` | `/admin/subscriptions` · `AdminPortalView` | web, EnsureUserIsAdmin | Khớp đường dẫn Vue |
| GET/HEAD `/admin/system/deployment` | `App\Livewire\Admin\System\DeploymentManager` | `/admin/system/deployment` · `AdminPortalView` | web, EnsureUserIsAdmin | Khớp đường dẫn Vue |
| GET/HEAD `/admin/teachers` | `App\Livewire\Admin\TeacherList` | `/admin/teachers` · `AdminPortalView` | web, EnsureUserIsAdmin | Khớp đường dẫn Vue |
| GET/HEAD `/admin/teachers/{publicId}` | `App\Livewire\Admin\TeacherDetail` | — | web, EnsureUserIsAdmin | Chưa có đối chiếu |
| GET/HEAD `/admin/tenants` | `App\Livewire\Admin\TenantManager` | `/admin/tenants` · `AdminPortalView` | web, EnsureUserIsAdmin | Khớp đường dẫn Vue |
| POST `/api/classes/{token}/join` | `App\Http\Controllers\ClassJoinInvitationController@apiJoin` | `/api/classes/{token}/join` · `join_by_invitation` | api, Authenticate:sanctum, EnsureUserIsActive, Illuminate\Routing\Middleware\ThrottleRequests:30,1 | Khớp đường dẫn Axum |
| GET/HEAD `/api/public/classes/{token}` | `App\Http\Controllers\ClassJoinInvitationController@getPublicInfo` | `/api/public/classes/{token}` · `get_public_invitation` | api, Illuminate\Routing\Middleware\ThrottleRequests:60,1 | Khớp đường dẫn Axum |
| GET/HEAD `/api/v1/assignment-publications/{publicId}/attachments/{index}` | `App\Http\Controllers\StudentAssignmentController@attachment` | — | api, Authenticate:sanctum, EnsureUserIsActive, ResolveWorkspace, EnsureTeacherGoogleDriveConnected | Chưa có đối chiếu |
| GET/HEAD `/api/v1/assignments` | `App\Http\Controllers\Api\V1\AssignmentApiController@index` | `/api/v1/assignments` · `list_assignments` | api, Authenticate:sanctum, EnsureUserIsActive, ResolveWorkspace, EnsureTeacherGoogleDriveConnected | Khớp đường dẫn Axum |
| PUT `/api/v1/assignments/{publicId}` | `App\Http\Controllers\Api\V1\AssignmentApiController@update` | — | api, Authenticate:sanctum, EnsureUserIsActive, ResolveWorkspace, EnsureTeacherGoogleDriveConnected, RequireWorkspaceRole:teacher | Chưa có đối chiếu |
| DELETE `/api/v1/assignments/{publicId}` | `App\Http\Controllers\Api\V1\AssignmentApiController@destroy` | `/api/v1/assignments/{public_id}` · `delete_assignment` | api, Authenticate:sanctum, EnsureUserIsActive, ResolveWorkspace, EnsureTeacherGoogleDriveConnected, RequireWorkspaceRole:teacher | Khớp đường dẫn Axum |
| GET/HEAD `/api/v1/assignments/{publicId}/attachments/{index}` | `App\Http\Controllers\StudentAssignmentController@teacherAttachment` | — | api, Authenticate:sanctum, EnsureUserIsActive, ResolveWorkspace, EnsureTeacherGoogleDriveConnected | Chưa có đối chiếu |
| GET/HEAD `/api/v1/attempts` | `App\Http\Controllers\Api\V1\AttemptApiController@index` | `/api/v1/attempts` · `list_my_attempts` | api, Authenticate:sanctum, EnsureUserIsActive, ResolveWorkspace, EnsureTeacherGoogleDriveConnected, RequireWorkspaceRole:student | Khớp đường dẫn Axum |
| POST `/api/v1/attempts/start/{assignment}` | `App\Http\Controllers\Api\V1\AttemptApiController@start` | `/api/v1/attempts/start/{assignment_public_id}` · `start_attempt` | api, Authenticate:sanctum, EnsureUserIsActive, ResolveWorkspace, EnsureTeacherGoogleDriveConnected, RequireWorkspaceRole:student | Khớp đường dẫn Axum |
| POST `/api/v1/attempts/{attempt}/answers` | `App\Http\Controllers\Api\V1\AttemptApiController@saveAnswer` | `/api/v1/attempts/{attempt_public_id}/answers` · `save_answer` | api, Authenticate:sanctum, EnsureUserIsActive, ResolveWorkspace, EnsureTeacherGoogleDriveConnected, RequireWorkspaceRole:student | Khớp đường dẫn Axum |
| GET/HEAD `/api/v1/attempts/{attempt}/media/{asset}` | `App\Http\Controllers\QuizMediaController@attempt` | — | api, Authenticate:sanctum, EnsureUserIsActive, ResolveWorkspace, EnsureTeacherGoogleDriveConnected, RequireWorkspaceRole:student | Chưa có đối chiếu |
| POST `/api/v1/attempts/{attempt}/submit` | `App\Http\Controllers\Api\V1\AttemptApiController@submit` | `/api/v1/attempts/{attempt_public_id}/submit` · `submit_attempt` | api, Authenticate:sanctum, EnsureUserIsActive, ResolveWorkspace, EnsureTeacherGoogleDriveConnected, RequireWorkspaceRole:student | Khớp đường dẫn Axum |
| GET/HEAD `/api/v1/attendance` | `App\Http\Controllers\Api\V1\PortalApiController@attendance` | — | api, Authenticate:sanctum, EnsureUserIsActive, ResolveWorkspace, EnsureTeacherGoogleDriveConnected, EnsureEasyCheckIntegrationEnabled, RequireWorkspaceRole:student | Loại theo phạm vi |
| GET/HEAD `/api/v1/auth/session` | `App\Http\Controllers\WorkspaceController@session` | `/api/v1/auth/session` · `session_info` | api, Authenticate:sanctum, EnsureUserIsActive, ResolveWorkspace, EnsureTeacherGoogleDriveConnected | Khớp đường dẫn Axum |
| GET/HEAD `/api/v1/classes` | `App\Http\Controllers\Api\V1\ClassroomApiController@index` | `/api/v1/classes` · `list_classes` | api, Authenticate:sanctum, EnsureUserIsActive, ResolveWorkspace, EnsureTeacherGoogleDriveConnected | Khớp đường dẫn Axum |
| POST `/api/v1/classes` | `App\Http\Controllers\Api\V1\ClassroomApiController@store` | `/api/v1/classes` · `create_class` | api, Authenticate:sanctum, EnsureUserIsActive, ResolveWorkspace, EnsureTeacherGoogleDriveConnected, RequireWorkspaceRole:teacher | Khớp đường dẫn Axum |
| GET/HEAD `/api/v1/classes/{classPublicId}/lessons/{lessonPublicId}/attachments/{index}` | `App\Http\Controllers\LessonAttachmentController` | — | api, Authenticate:sanctum, EnsureUserIsActive, ResolveWorkspace, EnsureTeacherGoogleDriveConnected | Chưa có đối chiếu |
| GET/HEAD `/api/v1/classes/{class}` | `App\Http\Controllers\Api\V1\ClassroomApiController@show` | `/api/v1/classes/{public_id}` · `show_class` | api, Authenticate:sanctum, EnsureUserIsActive, ResolveWorkspace, EnsureTeacherGoogleDriveConnected | Khớp đường dẫn Axum |
| GET/HEAD `/api/v1/classes/{class}/comments` | `App\Http\Controllers\Api\V1\StudentCommentApiController@index` | `/api/v1/classes/{public_id}/comments` · `list_student_comments` | api, Authenticate:sanctum, EnsureUserIsActive, ResolveWorkspace, EnsureTeacherGoogleDriveConnected | Khớp đường dẫn Axum |
| POST `/api/v1/classes/{class}/comments/bulk` | `App\Http\Controllers\Api\V1\StudentCommentApiController@saveBulk` | — | api, Authenticate:sanctum, EnsureUserIsActive, ResolveWorkspace, EnsureTeacherGoogleDriveConnected | Chưa có đối chiếu |
| POST `/api/v1/classes/{class}/comments/save` | `App\Http\Controllers\Api\V1\StudentCommentApiController@saveSingle` | — | api, Authenticate:sanctum, EnsureUserIsActive, ResolveWorkspace, EnsureTeacherGoogleDriveConnected | Chưa có đối chiếu |
| GET/HEAD `/api/v1/classes/{class}/comments/{student}/history` | `App\Http\Controllers\Api\V1\StudentCommentApiController@history` | — | api, Authenticate:sanctum, EnsureUserIsActive, ResolveWorkspace, EnsureTeacherGoogleDriveConnected | Chưa có đối chiếu |
| GET/HEAD `/api/v1/classes/{class}/feed` | `App\Http\Controllers\Api\V1\ClassFeedApiController@index` | `/api/v1/classes/{class_public_id}/feed` · `list_class_feed` | api, Authenticate:sanctum, EnsureUserIsActive, ResolveWorkspace, EnsureTeacherGoogleDriveConnected | Khớp đường dẫn Axum |
| POST `/api/v1/classes/{class}/feed` | `App\Http\Controllers\Api\V1\ClassFeedApiController@store` | `/api/v1/classes/{class_public_id}/feed` · `create_class_post` | api, Authenticate:sanctum, EnsureUserIsActive, ResolveWorkspace, EnsureTeacherGoogleDriveConnected, Illuminate\Routing\Middleware\ThrottleRequests:30,1 | Khớp đường dẫn Axum |
| PATCH `/api/v1/classes/{class}/feed/{post}` | `App\Http\Controllers\Api\V1\ClassFeedApiController@update` | — | api, Authenticate:sanctum, EnsureUserIsActive, ResolveWorkspace, EnsureTeacherGoogleDriveConnected | Chưa có đối chiếu |
| DELETE `/api/v1/classes/{class}/feed/{post}` | `App\Http\Controllers\Api\V1\ClassFeedApiController@destroy` | — | api, Authenticate:sanctum, EnsureUserIsActive, ResolveWorkspace, EnsureTeacherGoogleDriveConnected | Chưa có đối chiếu |
| GET/HEAD `/api/v1/classes/{class}/learning-summary` | `App\Http\Controllers\Api\V1\ClassroomApiController@learningSummary` | `/api/v1/classes/{public_id}/learning-summary` · `class_learning_summary` | api, Authenticate:sanctum, EnsureUserIsActive, ResolveWorkspace, EnsureTeacherGoogleDriveConnected, RequireWorkspaceRole:student | Khớp đường dẫn Axum |
| GET/HEAD `/api/v1/classes/{class}/members` | `App\Http\Controllers\Api\V1\ClassroomApiController@members` | `/api/v1/classes/{public_id}/members` · `list_members` | api, Authenticate:sanctum, EnsureUserIsActive, ResolveWorkspace, EnsureTeacherGoogleDriveConnected | Khớp đường dẫn Axum |
| GET/HEAD `/api/v1/classes/{class}/posts/{post}/attachments/{attachment}/download` | `App\Http\Controllers\ClassPostAttachmentController@download` | — | api, Authenticate:sanctum, EnsureUserIsActive, ResolveWorkspace, EnsureTeacherGoogleDriveConnected | Chưa có đối chiếu |
| GET/HEAD `/api/v1/classes/{class}/posts/{post}/attachments/{attachment}/view` | `App\Http\Controllers\ClassPostAttachmentController@view` | — | api, Authenticate:sanctum, EnsureUserIsActive, ResolveWorkspace, EnsureTeacherGoogleDriveConnected | Chưa có đối chiếu |
| GET/HEAD `/api/v1/classes/{class}/roadmap` | `App\Http\Controllers\Api\V1\ClassRoadmapApiController@index` | `/api/v1/classes/{class_public_id}/roadmap` · `list_roadmap_phases` | api, Authenticate:sanctum, EnsureUserIsActive, ResolveWorkspace, EnsureTeacherGoogleDriveConnected | Khớp đường dẫn Axum |
| POST `/api/v1/classes/{class}/roadmap` | `App\Http\Controllers\Api\V1\ClassRoadmapApiController@store` | `/api/v1/classes/{class_public_id}/roadmap` · `create_roadmap_phase` | api, Authenticate:sanctum, EnsureUserIsActive, ResolveWorkspace, EnsureTeacherGoogleDriveConnected | Khớp đường dẫn Axum |
| GET/HEAD `/api/v1/classes/{class}/roadmap/my-progress` | `App\Http\Controllers\Api\V1\ClassRoadmapSubItemApiController@myProgress` | `/api/v1/classes/{class_public_id}/roadmap/my-progress` · `student_my_roadmap_progress` | api, Authenticate:sanctum, EnsureUserIsActive, ResolveWorkspace, EnsureTeacherGoogleDriveConnected | Khớp đường dẫn Axum |
| PATCH `/api/v1/classes/{class}/roadmap/reorder` | `App\Http\Controllers\Api\V1\ClassRoadmapApiController@reorderAll` | — | api, Authenticate:sanctum, EnsureUserIsActive, ResolveWorkspace, EnsureTeacherGoogleDriveConnected, web | Chưa có đối chiếu |
| GET/HEAD `/api/v1/classes/{class}/roadmap/students` | `App\Http\Controllers\Api\V1\StudentRoadmapApiController@index` | — | api, Authenticate:sanctum, EnsureUserIsActive, ResolveWorkspace, EnsureTeacherGoogleDriveConnected | Chưa có đối chiếu |
| GET/HEAD `/api/v1/classes/{class}/roadmap/students/{student}` | `App\Http\Controllers\Api\V1\StudentRoadmapApiController@show` | — | api, Authenticate:sanctum, EnsureUserIsActive, ResolveWorkspace, EnsureTeacherGoogleDriveConnected | Chưa có đối chiếu |
| PATCH `/api/v1/classes/{class}/roadmap/students/{student}` | `App\Http\Controllers\Api\V1\StudentRoadmapApiController@update` | — | api, Authenticate:sanctum, EnsureUserIsActive, ResolveWorkspace, EnsureTeacherGoogleDriveConnected, web, Illuminate\Routing\Middleware\ThrottleRequests:60,1 | Chưa có đối chiếu |
| PATCH `/api/v1/classes/{class}/roadmap/{roadmap}` | `App\Http\Controllers\Api\V1\ClassRoadmapApiController@update` | — | api, Authenticate:sanctum, EnsureUserIsActive, ResolveWorkspace, EnsureTeacherGoogleDriveConnected | Chưa có đối chiếu |
| DELETE `/api/v1/classes/{class}/roadmap/{roadmap}` | `App\Http\Controllers\Api\V1\ClassRoadmapApiController@destroy` | — | api, Authenticate:sanctum, EnsureUserIsActive, ResolveWorkspace, EnsureTeacherGoogleDriveConnected | Chưa có đối chiếu |
| GET/HEAD `/api/v1/classes/{class}/roadmap/{roadmap}/matrix` | `App\Http\Controllers\Api\V1\ClassRoadmapSubItemApiController@matrix` | — | api, Authenticate:sanctum, EnsureUserIsActive, ResolveWorkspace, EnsureTeacherGoogleDriveConnected | Chưa có đối chiếu |
| POST `/api/v1/classes/{class}/roadmap/{roadmap}/reorder` | `App\Http\Controllers\Api\V1\ClassRoadmapApiController@reorder` | — | api, Authenticate:sanctum, EnsureUserIsActive, ResolveWorkspace, EnsureTeacherGoogleDriveConnected | Chưa có đối chiếu |
| GET/HEAD `/api/v1/classes/{class}/roadmap/{roadmap}/sub-items` | `App\Http\Controllers\Api\V1\ClassRoadmapSubItemApiController@index` | — | api, Authenticate:sanctum, EnsureUserIsActive, ResolveWorkspace, EnsureTeacherGoogleDriveConnected | Chưa có đối chiếu |
| POST `/api/v1/classes/{class}/roadmap/{roadmap}/sub-items` | `App\Http\Controllers\Api\V1\ClassRoadmapSubItemApiController@store` | — | api, Authenticate:sanctum, EnsureUserIsActive, ResolveWorkspace, EnsureTeacherGoogleDriveConnected | Chưa có đối chiếu |
| PUT `/api/v1/classes/{class}/roadmap/{roadmap}/sub-items/reorder` | `App\Http\Controllers\Api\V1\ClassRoadmapSubItemApiController@reorder` | — | api, Authenticate:sanctum, EnsureUserIsActive, ResolveWorkspace, EnsureTeacherGoogleDriveConnected | Chưa có đối chiếu |
| GET/HEAD `/api/v1/classes/{class}/roadmap/{roadmap}/sub-items/{subItem}` | `App\Http\Controllers\Api\V1\ClassRoadmapSubItemApiController@show` | — | api, Authenticate:sanctum, EnsureUserIsActive, ResolveWorkspace, EnsureTeacherGoogleDriveConnected | Chưa có đối chiếu |
| PUT `/api/v1/classes/{class}/roadmap/{roadmap}/sub-items/{subItem}` | `App\Http\Controllers\Api\V1\ClassRoadmapSubItemApiController@update` | — | api, Authenticate:sanctum, EnsureUserIsActive, ResolveWorkspace, EnsureTeacherGoogleDriveConnected | Chưa có đối chiếu |
| DELETE `/api/v1/classes/{class}/roadmap/{roadmap}/sub-items/{subItem}` | `App\Http\Controllers\Api\V1\ClassRoadmapSubItemApiController@destroy` | — | api, Authenticate:sanctum, EnsureUserIsActive, ResolveWorkspace, EnsureTeacherGoogleDriveConnected | Chưa có đối chiếu |
| POST `/api/v1/classes/{class}/roadmap/{roadmap}/sub-items/{subItem}/duplicate` | `App\Http\Controllers\Api\V1\ClassRoadmapSubItemApiController@duplicate` | — | api, Authenticate:sanctum, EnsureUserIsActive, ResolveWorkspace, EnsureTeacherGoogleDriveConnected | Chưa có đối chiếu |
| GET/HEAD `/api/v1/classes/{class}/roadmap/{roadmap}/sub-items/{subItem}/evaluations` | `App\Http\Controllers\Api\V1\ClassRoadmapSubItemApiController@evaluations` | — | api, Authenticate:sanctum, EnsureUserIsActive, ResolveWorkspace, EnsureTeacherGoogleDriveConnected | Chưa có đối chiếu |
| POST `/api/v1/classes/{class}/roadmap/{roadmap}/sub-items/{subItem}/evaluations` | `App\Http\Controllers\Api\V1\ClassRoadmapSubItemApiController@saveEvaluations` | — | api, Authenticate:sanctum, EnsureUserIsActive, ResolveWorkspace, EnsureTeacherGoogleDriveConnected | Chưa có đối chiếu |
| GET/HEAD `/api/v1/classes/{class}/roadmap/{roadmap}/sub-items/{subItem}/history/{student}` | `App\Http\Controllers\Api\V1\ClassRoadmapSubItemApiController@studentHistory` | — | api, Authenticate:sanctum, EnsureUserIsActive, ResolveWorkspace, EnsureTeacherGoogleDriveConnected | Chưa có đối chiếu |
| POST `/api/v1/classes/{class}/roadmap/{roadmap}/toggle` | `App\Http\Controllers\Api\V1\ClassRoadmapApiController@toggle` | — | api, Authenticate:sanctum, EnsureUserIsActive, ResolveWorkspace, EnsureTeacherGoogleDriveConnected | Chưa có đối chiếu |
| GET/HEAD `/api/v1/dashboard` | `App\Http\Controllers\Api\V1\PortalApiController@dashboard` | `/api/v1/dashboard` · `unified_dashboard` | api, Authenticate:sanctum, EnsureUserIsActive, ResolveWorkspace, EnsureTeacherGoogleDriveConnected, RequireWorkspaceRole:student | Khớp đường dẫn Axum |
| GET/HEAD `/api/v1/exam-imports` | `App\Http\Controllers\ExamImportController@index` | `/api/v1/exam-imports` · `list_exam_imports` | api, Authenticate:sanctum, EnsureUserIsActive, ResolveWorkspace, EnsureTeacherGoogleDriveConnected, RequireWorkspaceRole:teacher, Illuminate\Routing\Middleware\ThrottleRequests:20,1 | Khớp đường dẫn Axum |
| POST `/api/v1/exam-imports` | `App\Http\Controllers\ExamImportController@store` | `/api/v1/exam-imports` · `stage_exam_import` | api, Authenticate:sanctum, EnsureUserIsActive, ResolveWorkspace, EnsureTeacherGoogleDriveConnected, RequireWorkspaceRole:teacher, Illuminate\Routing\Middleware\ThrottleRequests:20,1 | Khớp đường dẫn Axum |
| GET/HEAD `/api/v1/exam-imports/templates` | `App\Http\Controllers\ExamImportController@templates` | — | api, Authenticate:sanctum, EnsureUserIsActive, ResolveWorkspace, EnsureTeacherGoogleDriveConnected, RequireWorkspaceRole:teacher, Illuminate\Routing\Middleware\ThrottleRequests:20,1 | Chưa có đối chiếu |
| POST `/api/v1/exam-imports/templates` | `App\Http\Controllers\ExamImportController@saveTemplate` | — | api, Authenticate:sanctum, EnsureUserIsActive, ResolveWorkspace, EnsureTeacherGoogleDriveConnected, RequireWorkspaceRole:teacher, Illuminate\Routing\Middleware\ThrottleRequests:20,1 | Chưa có đối chiếu |
| GET/HEAD `/api/v1/exam-imports/{publicId}` | `App\Http\Controllers\ExamImportController@show` | `/api/v1/exam-imports/{public_id}` · `show_exam_import` | api, Authenticate:sanctum, EnsureUserIsActive, ResolveWorkspace, EnsureTeacherGoogleDriveConnected, RequireWorkspaceRole:teacher, Illuminate\Routing\Middleware\ThrottleRequests:20,1 | Khớp đường dẫn Axum |
| PATCH `/api/v1/exam-imports/{publicId}` | `App\Http\Controllers\ExamImportController@update` | — | api, Authenticate:sanctum, EnsureUserIsActive, ResolveWorkspace, EnsureTeacherGoogleDriveConnected, RequireWorkspaceRole:teacher, Illuminate\Routing\Middleware\ThrottleRequests:20,1 | Chưa có đối chiếu |
| POST `/api/v1/exam-imports/{publicId}/answers` | `App\Http\Controllers\ExamImportController@answers` | — | api, Authenticate:sanctum, EnsureUserIsActive, ResolveWorkspace, EnsureTeacherGoogleDriveConnected, RequireWorkspaceRole:teacher, Illuminate\Routing\Middleware\ThrottleRequests:20,1 | Chưa có đối chiếu |
| POST `/api/v1/exam-imports/{publicId}/commit` | `App\Http\Controllers\ExamImportController@commit` | `/api/v1/exam-imports/{public_id}/commit` · `commit_exam_import` | api, Authenticate:sanctum, EnsureUserIsActive, ResolveWorkspace, EnsureTeacherGoogleDriveConnected, RequireWorkspaceRole:teacher, Illuminate\Routing\Middleware\ThrottleRequests:20,1 | Khớp đường dẫn Axum |
| GET/HEAD `/api/v1/exam-imports/{publicId}/source` | `App\Http\Controllers\ExamImportController@source` | — | api, Authenticate:sanctum, EnsureUserIsActive, ResolveWorkspace, EnsureTeacherGoogleDriveConnected, RequireWorkspaceRole:teacher, Illuminate\Routing\Middleware\ThrottleRequests:20,1 | Chưa có đối chiếu |
| GET/HEAD `/api/v1/files/{public_id}` | `App\Http\Controllers\TeacherFileController@download` | — | api, Authenticate:sanctum, EnsureUserIsActive, ResolveWorkspace, EnsureTeacherGoogleDriveConnected | Chưa có đối chiếu |
| DELETE `/api/v1/files/{public_id}` | `App\Http\Controllers\TeacherFileController@destroy` | `/api/v1/files/{public_id}` · `delete_teacher_file` | api, Authenticate:sanctum, EnsureUserIsActive, ResolveWorkspace, EnsureTeacherGoogleDriveConnected | Khớp đường dẫn Axum |
| PATCH `/api/v1/files/{public_id}/move` | `App\Http\Controllers\TeacherFileController@move` | — | api, Authenticate:sanctum, EnsureUserIsActive, ResolveWorkspace, EnsureTeacherGoogleDriveConnected | Chưa có đối chiếu |
| PATCH `/api/v1/files/{public_id}/rename` | `App\Http\Controllers\TeacherFileController@rename` | — | api, Authenticate:sanctum, EnsureUserIsActive, ResolveWorkspace, EnsureTeacherGoogleDriveConnected | Chưa có đối chiếu |
| GET/HEAD `/api/v1/files/{public_id}/view` | `App\Http\Controllers\TeacherFileController@view` | — | api, Authenticate:sanctum, EnsureUserIsActive, ResolveWorkspace, EnsureTeacherGoogleDriveConnected | Chưa có đối chiếu |
| POST `/api/v1/google-drive/disconnect` | `App\Http\Controllers\GoogleDriveConnectionController@disconnect` | `/api/v1/google-drive/disconnect` · `drive_disconnect` | api, Authenticate:sanctum, EnsureUserIsActive, ResolveWorkspace, EnsureTeacherGoogleDriveConnected | Khớp đường dẫn Axum |
| GET/HEAD `/api/v1/google-drive/status` | `App\Http\Controllers\GoogleDriveConnectionController@status` | `/api/v1/google-drive/status` · `drive_status` | api, Authenticate:sanctum, EnsureUserIsActive, ResolveWorkspace, EnsureTeacherGoogleDriveConnected | Khớp đường dẫn Axum |
| GET/HEAD `/api/v1/learning/assignments` | `App\Http\Controllers\Api\V1\AssignmentApiController@index` | `/api/v1/learning/assignments` · `publications::list_student_assignments` | api, Authenticate:sanctum, EnsureUserIsActive, ResolveWorkspace, EnsureTeacherGoogleDriveConnected | Khớp đường dẫn Axum |
| GET/HEAD `/api/v1/learning/results` | `App\Http\Controllers\Api\V1\PortalApiController@results` | `/api/v1/learning/results` · `learning_results_overview` | api, Authenticate:sanctum, EnsureUserIsActive, ResolveWorkspace, EnsureTeacherGoogleDriveConnected, RequireWorkspaceRole:student | Khớp đường dẫn Axum |
| GET/HEAD `/api/v1/learning/results/{public_id}` | `App\Http\Controllers\Api\V1\PortalApiController@resultDetail` | `/api/v1/learning/results/{class_public_id}` · `learning_results_by_class` | api, Authenticate:sanctum, EnsureUserIsActive, ResolveWorkspace, EnsureTeacherGoogleDriveConnected, RequireWorkspaceRole:student | Khớp đường dẫn Axum |
| GET/HEAD `/api/v1/me` | `App\Http\Controllers\Api\V1\UserApiController@me` | `/api/v1/me` · `me` | api, Authenticate:sanctum, EnsureUserIsActive, ResolveWorkspace, EnsureTeacherGoogleDriveConnected | Khớp đường dẫn Axum |
| POST `/api/v1/me/avatar` | `App\Http\Controllers\Api\V1\UserApiController@updateAvatar` | `/api/v1/me/avatar` · `upload_avatar` | api, Authenticate:sanctum, EnsureUserIsActive, ResolveWorkspace, EnsureTeacherGoogleDriveConnected | Khớp đường dẫn Axum |
| DELETE `/api/v1/me/avatar` | `App\Http\Controllers\Api\V1\UserApiController@deleteAvatar` | — | api, Authenticate:sanctum, EnsureUserIsActive, ResolveWorkspace, EnsureTeacherGoogleDriveConnected | Chưa có đối chiếu |
| PATCH `/api/v1/me/name` | `App\Http\Controllers\Api\V1\UserApiController@updateName` | `/api/v1/me/name` · `update_profile_name` | api, Authenticate:sanctum, EnsureUserIsActive, ResolveWorkspace, EnsureTeacherGoogleDriveConnected | Khớp đường dẫn Axum |
| PUT `/api/v1/me/name` | `App\Http\Controllers\Api\V1\UserApiController@updateName` | — | api, Authenticate:sanctum, EnsureUserIsActive, ResolveWorkspace, EnsureTeacherGoogleDriveConnected | Chưa có đối chiếu |
| GET/HEAD `/api/v1/notifications` | `App\Http\Controllers\Api\V1\NotificationApiController@index` | `/api/v1/notifications` · `list_notifications` | api, Authenticate:sanctum, EnsureUserIsActive, ResolveWorkspace, EnsureTeacherGoogleDriveConnected | Khớp đường dẫn Axum |
| GET/HEAD `/api/v1/notifications/push-public-key` | `App\Http\Controllers\Api\V1\NotificationApiController@pushPublicKey` | — | api, Authenticate:sanctum, EnsureUserIsActive, ResolveWorkspace, EnsureTeacherGoogleDriveConnected | Chưa có đối chiếu |
| POST `/api/v1/notifications/push-subscriptions` | `App\Http\Controllers\Api\V1\NotificationApiController@subscribePush` | — | api, Authenticate:sanctum, EnsureUserIsActive, ResolveWorkspace, EnsureTeacherGoogleDriveConnected | Chưa có đối chiếu |
| DELETE `/api/v1/notifications/push-subscriptions` | `App\Http\Controllers\Api\V1\NotificationApiController@unsubscribePush` | — | api, Authenticate:sanctum, EnsureUserIsActive, ResolveWorkspace, EnsureTeacherGoogleDriveConnected | Chưa có đối chiếu |
| POST `/api/v1/notifications/read-all` | `App\Http\Controllers\Api\V1\NotificationApiController@markAllRead` | `/api/v1/notifications/read-all` · `mark_all_read` | api, Authenticate:sanctum, EnsureUserIsActive, ResolveWorkspace, EnsureTeacherGoogleDriveConnected | Khớp đường dẫn Axum |
| GET/HEAD `/api/v1/notifications/unread-count` | `App\Http\Controllers\Api\V1\NotificationApiController@unreadCount` | `/api/v1/notifications/unread-count` · `unread_count` | api, Authenticate:sanctum, EnsureUserIsActive, ResolveWorkspace, EnsureTeacherGoogleDriveConnected | Khớp đường dẫn Axum |
| GET/HEAD `/api/v1/notifications/{public_id}` | `App\Http\Controllers\Api\V1\NotificationApiController@show` | — | api, Authenticate:sanctum, EnsureUserIsActive, ResolveWorkspace, EnsureTeacherGoogleDriveConnected | Chưa có đối chiếu |
| POST/PATCH `/api/v1/notifications/{public_id}/read` | `App\Http\Controllers\Api\V1\NotificationApiController@markRead` | `/api/v1/notifications/{public_id}/read` · `mark_read` | api, Authenticate:sanctum, EnsureUserIsActive, ResolveWorkspace, EnsureTeacherGoogleDriveConnected | Khớp đường dẫn Axum |
| GET/HEAD `/api/v1/question-banks` | `App\Http\Controllers\Api\V1\QuestionApiController@banks` | `/api/v1/question-banks` · `list_banks` | api, Authenticate:sanctum, EnsureUserIsActive, ResolveWorkspace, EnsureTeacherGoogleDriveConnected, RequireWorkspaceRole:teacher | Khớp đường dẫn Axum |
| GET/HEAD `/api/v1/questions` | `App\Http\Controllers\Api\V1\QuestionApiController@questions` | `/api/v1/questions` · `list_questions` | api, Authenticate:sanctum, EnsureUserIsActive, ResolveWorkspace, EnsureTeacherGoogleDriveConnected, RequireWorkspaceRole:teacher | Khớp đường dẫn Axum |
| GET/HEAD `/api/v1/questions/{question}/media/{asset}` | `App\Http\Controllers\QuizMediaController@question` | — | api, Authenticate:sanctum, EnsureUserIsActive, ResolveWorkspace, EnsureTeacherGoogleDriveConnected, RequireWorkspaceRole:teacher | Chưa có đối chiếu |
| GET/HEAD `/api/v1/quiz-assignments` | `App\Http\Controllers\Api\V1\QuizApiController@assignments` | `/api/v1/quiz-assignments` · `extra::list_quiz_assignments` | api, Authenticate:sanctum, EnsureUserIsActive, ResolveWorkspace, EnsureTeacherGoogleDriveConnected | Khớp đường dẫn Axum |
| GET/HEAD `/api/v1/quizzes` | `App\Http\Controllers\Api\V1\QuizApiController@quizzes` | `/api/v1/quizzes` · `list_quizzes` | api, Authenticate:sanctum, EnsureUserIsActive, ResolveWorkspace, EnsureTeacherGoogleDriveConnected, RequireWorkspaceRole:teacher | Khớp đường dẫn Axum |
| GET/HEAD `/api/v1/schedules` | `App\Http\Controllers\Api\V1\PortalApiController@schedules` | `/api/v1/schedules` · `student_weekly_schedules` | api, Authenticate:sanctum, EnsureUserIsActive, ResolveWorkspace, EnsureTeacherGoogleDriveConnected, RequireWorkspaceRole:student | Khớp đường dẫn Axum |
| GET/HEAD `/api/v1/students/me` | `App\Http\Controllers\Api\V1\UserApiController@studentMe` | — | api, Authenticate:sanctum, EnsureUserIsActive, ResolveWorkspace, EnsureTeacherGoogleDriveConnected, RequireWorkspaceRole:student | Chưa có đối chiếu |
| GET/HEAD `/api/v1/submission-files/{publicId}` | `App\Http\Controllers\StudentAssignmentController@file` | — | api, Authenticate:sanctum, EnsureUserIsActive, ResolveWorkspace, EnsureTeacherGoogleDriveConnected | Chưa có đối chiếu |
| GET/HEAD `/api/v1/submissions` | `App\Http\Controllers\Api\V1\AssignmentApiController@submissions` | — | api, Authenticate:sanctum, EnsureUserIsActive, ResolveWorkspace, EnsureTeacherGoogleDriveConnected | Chưa có đối chiếu |
| POST `/api/v1/submissions/{publication}` | `App\Http\Controllers\Api\V1\AssignmentApiController@submit` | `/api/v1/submissions/{publication_public_id}` · `submit_assignment` | api, Authenticate:sanctum, EnsureUserIsActive, ResolveWorkspace, EnsureTeacherGoogleDriveConnected, RequireWorkspaceRole:student | Khớp đường dẫn Axum |
| POST `/api/v1/workspaces/{publicId}/role` | `App\Http\Controllers\WorkspaceController@role` | `/api/v1/workspaces/{public_id}/role` · `switch_role` | api, Authenticate:sanctum, EnsureUserIsActive, ResolveWorkspace, EnsureTeacherGoogleDriveConnected | Khớp đường dẫn Axum |
| POST `/api/v1/workspaces/{publicId}/switch` | `App\Http\Controllers\WorkspaceController@switch` | `/api/v1/workspaces/{public_id}/switch` · `switch_workspace` | api, Authenticate:sanctum, EnsureUserIsActive, ResolveWorkspace, EnsureTeacherGoogleDriveConnected | Khớp đường dẫn Axum |
| GET/HEAD `/app` | `Closure` | `/app` · `pwa_launch_gateway` | web | Khớp đường dẫn Axum |
| GET/HEAD `/auth/exchange` | `App\Http\Controllers\Auth\GoogleAuthController@exchange` | — | web | Chưa có đối chiếu |
| GET/HEAD `/auth/google` | `App\Http\Controllers\Auth\GoogleAuthController@redirect` | `/api/v1/auth/google/url` · `google_login_url` | web | Ứng viên API/Rust |
| GET/HEAD `/auth/google/callback` | `App\Http\Controllers\Auth\GoogleAuthController@callback` | — | web | Chưa có đối chiếu |
| GET/HEAD `/auth/google/cancel` | `App\Http\Controllers\Auth\GoogleAuthController@cancelLink` | — | web | Chưa có đối chiếu |
| GET/HEAD `/auth/google/drive` | `App\Http\Controllers\GoogleDriveConnectionController@connect` | — | web, Authenticate, EnsureUserIsActive | Chưa có đối chiếu |
| GET/HEAD `/auth/google/drive/callback` | `App\Http\Controllers\GoogleDriveConnectionController@callback` | — | web, Authenticate, EnsureUserIsActive | Chưa có đối chiếu |
| GET/HEAD `/auth/google/link` | `App\Http\Controllers\Auth\GoogleAuthController@showOnboarding` | — | web, EnsureEasyCheckIntegrationEnabled | Loại theo phạm vi |
| POST `/auth/google/link` | `App\Http\Controllers\Auth\GoogleAuthController@linkConnectionCode` | — | web, EnsureEasyCheckIntegrationEnabled | Loại theo phạm vi |
| GET/HEAD `/auth/google/onboarding` | `App\Http\Controllers\Auth\GoogleAuthController@showOnboarding` | `/onboarding` · `OnboardingView` | web | Ứng viên giao diện |
| POST `/auth/google/register` | `App\Http\Controllers\Auth\GoogleAuthController@registerNewUser` | — | web | Chưa có đối chiếu |
| GET/HEAD `/auth/session` | `App\Http\Controllers\WorkspaceController@session` | — | web, Authenticate, EnsureUserIsActive | Chưa có đối chiếu |
| GET/HEAD `/bao-mat` | `App\Http\Controllers\PublicPageController@security` | `/bao-mat` · `PublicTopicView` | web | Khớp đường dẫn Vue |
| GET/HEAD `/classes/{class}/posts/{post}/attachments/{attachment}/download` | `App\Http\Controllers\ClassPostAttachmentController@download` | — | web, Authenticate, EnsureUserIsActive | Chưa có đối chiếu |
| GET/HEAD `/classes/{class}/posts/{post}/attachments/{attachment}/view` | `App\Http\Controllers\ClassPostAttachmentController@view` | — | web, Authenticate, EnsureUserIsActive | Chưa có đối chiếu |
| GET/HEAD `/data-deletion` | `App\Http\Controllers\PublicPageController@dataDeletion` | `/data-deletion` · `LegalView` | web | Khớp đường dẫn Vue |
| GET/HEAD `/diem-danh` | `App\Http\Controllers\PublicPageController@attendance` | — | web, EnsureEasyCheckIntegrationEnabled | Loại theo phạm vi |
| GET/HEAD `/easyconnect-va-easycheck` | `App\Http\Controllers\PublicPageController@easyconnectVsEasycheck` | — | web | Loại theo phạm vi |
| GET/HEAD `/faq` | `App\Http\Controllers\PublicPageController@faq` | `/faq` · `FaqView` | web | Khớp đường dẫn Vue |
| GET/HEAD `/files/{publicId}` | `App\Http\Controllers\TeacherFileController@download` | — | web, Authenticate, EnsureUserIsActive | Chưa có đối chiếu |
| DELETE `/files/{publicId}` | `App\Http\Controllers\TeacherFileController@destroy` | — | web, Authenticate, EnsureUserIsActive | Chưa có đối chiếu |
| PATCH `/files/{publicId}/move` | `App\Http\Controllers\TeacherFileController@move` | — | web, Authenticate, EnsureUserIsActive | Chưa có đối chiếu |
| PATCH `/files/{publicId}/rename` | `App\Http\Controllers\TeacherFileController@rename` | — | web, Authenticate, EnsureUserIsActive | Chưa có đối chiếu |
| GET/HEAD `/files/{publicId}/view` | `App\Http\Controllers\TeacherFileController@view` | — | web, Authenticate, EnsureUserIsActive | Chưa có đối chiếu |
| POST `/forgot-password` | `App\Http\Controllers\Auth\AccountSecurityController@forgot` | `/api/v1/auth/forgot-password` · `forgot_password` | web, Illuminate\Routing\Middleware\ThrottleRequests:5,1 | Ứng viên API/Rust |
| GET/HEAD `/gioi-thieu` | `App\Http\Controllers\PublicPageController@about` | `/gioi-thieu` · `PublicTopicView` | web | Khớp đường dẫn Vue |
| POST `/google-drive/disconnect` | `App\Http\Controllers\GoogleDriveConnectionController@disconnect` | — | web, Authenticate, EnsureUserIsActive | Chưa có đối chiếu |
| GET/HEAD `/google-drive/status` | `App\Http\Controllers\GoogleDriveConnectionController@status` | — | web, Authenticate, EnsureUserIsActive | Chưa có đối chiếu |
| GET/HEAD `/hoc-phi` | `App\Http\Controllers\PublicPageController@tuition` | — | web, EnsureEasyCheckIntegrationEnabled | Loại theo phạm vi |
| GET/HEAD `/hoc-sinh` | `App\Http\Controllers\PublicPageController@students` | `/hoc-sinh` · `PublicTopicView` | web | Khớp đường dẫn Vue |
| GET/HEAD `/huong-dan` | `App\Http\Controllers\PublicPageController@guide` | `/huong-dan` · `GuideHubView` | web | Khớp đường dẫn Vue |
| GET/HEAD `/huong-dan-cai-dat` | `App\Http\Controllers\PublicPageController@installGuide` | `/huong-dan-cai-dat` · `PublicTopicView` | web | Khớp đường dẫn Vue |
| GET/HEAD `/huong-dan/{role}` | `App\Http\Controllers\PublicPageController@guideRole` | `/huong-dan/:role` · `GuideHubView` | web | Khớp đường dẫn Vue |
| GET/HEAD `/huong-dan/{role}/{slug}` | `App\Http\Controllers\PublicPageController@guideArticle` | `/huong-dan/:role/:slug` · `GuideArticleView` | web | Khớp đường dẫn Vue |
| GET/HEAD `/j/{token}` | `App\Http\Controllers\ClassJoinInvitationController@show` | `/j/:token` · `ClassInvitationView` | web, Illuminate\Routing\Middleware\ThrottleRequests:60,1 | Khớp đường dẫn Vue |
| POST `/j/{token}/join` | `App\Http\Controllers\ClassJoinInvitationController@submitJoin` | `/api/classes/{token}/join` · `join_by_invitation` | web, Illuminate\Routing\Middleware\ThrottleRequests:30,1 | Ứng viên API/Rust |
| GET/HEAD `/ket-qua-hoc-tap` | `App\Http\Controllers\PublicPageController@learningResults` | `/ket-qua-hoc-tap` · `PublicTopicView` | web | Khớp đường dẫn Vue |
| GET/HEAD `/learning/assignments` | `App\Http\Controllers\StudentAssignmentController@index` | `/student/assignments` · `StudentAssignmentsView` | web, Authenticate:web, EnsureUserIsActive, Illuminate\Routing\Middleware\ThrottleRequests:60,1 | Ứng viên giao diện |
| GET/HEAD `/learning/assignments/csrf` | `App\Http\Controllers\StudentAssignmentController@csrf` | — | web, Authenticate:web, EnsureUserIsActive, Illuminate\Routing\Middleware\ThrottleRequests:60,1 | Chưa có đối chiếu |
| GET/HEAD `/learning/assignments/{publicId}` | `App\Http\Controllers\StudentAssignmentController@show` | — | web, Authenticate:web, EnsureUserIsActive, Illuminate\Routing\Middleware\ThrottleRequests:60,1 | Chưa có đối chiếu |
| GET/HEAD `/learning/assignments/{publicId}/attachments/{index}` | `App\Http\Controllers\StudentAssignmentController@attachment` | — | web, Authenticate, EnsureUserIsActive | Chưa có đối chiếu |
| POST `/learning/assignments/{publicId}/submit` | `App\Http\Controllers\StudentAssignmentController@submit` | — | web, Authenticate:web, EnsureUserIsActive, Illuminate\Routing\Middleware\ThrottleRequests:60,1 | Chưa có đối chiếu |
| GET/HEAD `/learning/classes/{classPublicId}/lessons/{lessonPublicId}/attachments/{index}` | `App\Http\Controllers\LessonAttachmentController` | — | web, Authenticate:web, EnsureUserIsActive, Illuminate\Routing\Middleware\ThrottleRequests:60,1 | Chưa có đối chiếu |
| GET/HEAD `/learning/essay-feedback/{publicId}/{index}` | `App\Http\Controllers\EssayFeedbackController` | — | web, Authenticate:web, EnsureUserIsActive, Illuminate\Routing\Middleware\ThrottleRequests:60,1 | Chưa có đối chiếu |
| GET/HEAD `/learning/file-preview-module` | `Closure` | — | web, Authenticate:web, EnsureUserIsActive, Illuminate\Routing\Middleware\ThrottleRequests:60,1 | Chưa có đối chiếu |
| GET/HEAD `/learning/file-preview-style` | `Closure` | — | web, Authenticate:web, EnsureUserIsActive, Illuminate\Routing\Middleware\ThrottleRequests:60,1 | Chưa có đối chiếu |
| GET/HEAD `/learning/submissions/{publicId}/file` | `App\Http\Controllers\StudentAssignmentController@file` | — | web, Authenticate:web, EnsureUserIsActive, Illuminate\Routing\Middleware\ThrottleRequests:60,1 | Chưa có đối chiếu |
| GET/HEAD `/learning/teacher-assignments/{publicId}/attachments/{index}` | `App\Http\Controllers\StudentAssignmentController@teacherAttachment` | — | web, Authenticate:web, EnsureUserIsActive, Illuminate\Routing\Middleware\ThrottleRequests:60,1 | Chưa có đối chiếu |
| GET/HEAD `/livewire-17a1513b/css/{component}.css` | `Closure` | — | — | Hạ tầng Laravel |
| GET/HEAD `/livewire-17a1513b/css/{component}.global.css` | `Closure` | — | — | Hạ tầng Laravel |
| GET/HEAD `/livewire-17a1513b/js/{component}.js` | `Closure` | — | — | Hạ tầng Laravel |
| GET/HEAD `/livewire-17a1513b/livewire.csp.min.js.map` | `Livewire\Mechanisms\FrontendAssets\FrontendAssets@cspMaps` | — | — | Hạ tầng Laravel |
| GET/HEAD `/livewire-17a1513b/livewire.js` | `Livewire\Mechanisms\FrontendAssets\FrontendAssets@returnJavaScriptAsFile` | — | — | Hạ tầng Laravel |
| GET/HEAD `/livewire-17a1513b/livewire.min.js.map` | `Livewire\Mechanisms\FrontendAssets\FrontendAssets@maps` | — | — | Hạ tầng Laravel |
| GET/HEAD `/livewire-17a1513b/preview-file/{filename}` | `Livewire\Features\SupportFileUploads\FilePreviewController@handle` | — | web | Hạ tầng Laravel |
| POST `/livewire-17a1513b/update` | `Livewire\Mechanisms\HandleRequests\HandleRequests@handleUpdate` | — | web, Livewire\Mechanisms\HandleRequests\RequireLivewireHeaders | Hạ tầng Laravel |
| POST `/livewire-17a1513b/upload-file` | `Livewire\Features\SupportFileUploads\FileUploadController@handle` | — | web, Authenticate, EnsureUserIsActive, Illuminate\Routing\Middleware\ThrottleRequests:20,10, ValidateTemporaryUpload | Hạ tầng Laravel |
| GET/HEAD `/llms-full.txt` | `App\Http\Controllers\PublicPageController@llmsFullTxt` | `/llms-full.txt` · `llms_full_txt` | web | Khớp đường dẫn Axum |
| GET/HEAD `/llms.txt` | `App\Http\Controllers\PublicPageController@llmsTxt` | `/llms.txt` · `llms_txt` | web | Khớp đường dẫn Axum |
| GET/HEAD `/login` | `App\Http\Controllers\Auth\AuthController@showLogin` | `/login` · `LoginView` | web | Khớp đường dẫn Vue |
| POST `/login` | `App\Http\Controllers\Auth\AuthController@login` | `/api/v1/auth/login` · `login` | web, Illuminate\Routing\Middleware\ThrottleRequests:30,1 | Ứng viên API/Rust |
| POST `/logout` | `App\Http\Controllers\Auth\GoogleAuthController@logout` | `/api/v1/auth/logout` · `logout` | web | Ứng viên API/Rust |
| GET/HEAD `/manifest.webmanifest` | `App\Http\Controllers\TenantManifestController@show` | `/manifest.webmanifest` · `manifest` | web | Khớp đường dẫn Axum |
| GET/HEAD `/media/{directory}/{filename}` | `App\Http\Controllers\BusinessMediaController` | — | web, Illuminate\Routing\Middleware\ThrottleRequests:120,1 | Chưa có đối chiếu |
| GET/HEAD `/onboarding` | `App\Livewire\Auth\Onboarding` | `/onboarding` · `OnboardingView` | web, Authenticate, EnsureUserIsActive | Khớp đường dẫn Vue |
| GET/HEAD `/phu-huynh` | `App\Http\Controllers\PublicPageController@parents` | — | web, EnsureEasyCheckIntegrationEnabled | Loại theo phạm vi |
| GET/HEAD `/portal` | `App\Http\Controllers\PortalEntryController` | — | web | Loại theo phạm vi |
| GET/HEAD `/portal/config.js` | `App\Http\Controllers\PortalEntryController@configuration` | — | web | Loại theo phạm vi |
| GET/HEAD `/portal/{page}` | `App\Http\Controllers\PortalEntryController` | — | web | Loại theo phạm vi |
| GET/HEAD `/pricing` | `App\Http\Controllers\PublicPageController@pricing` | `/pricing` · `PricingView` | web | Khớp đường dẫn Vue |
| GET/HEAD `/privacy-policy` | `App\Http\Controllers\PublicPageController@privacyPolicy` | `/privacy-policy` · `LegalView` | web | Khớp đường dẫn Vue |
| GET/HEAD `/recover-account` | `App\Http\Controllers\Auth\AccountSecurityController@recoveryForm` | `/recover-account` · `RecoverAccountView` | web, Illuminate\Routing\Middleware\ThrottleRequests:5,1 | Khớp đường dẫn Vue |
| POST `/recover-account` | `App\Http\Controllers\Auth\AccountSecurityController@recover` | `/api/v1/auth/recover-account` · `recover_account_offline` | web, Illuminate\Routing\Middleware\ThrottleRequests:5,1 | Ứng viên API/Rust |
| GET/HEAD `/register` | `App\Http\Controllers\Auth\AuthController@showRegister` | `/register` · `RegisterView` | web | Khớp đường dẫn Vue |
| POST `/register` | `App\Http\Controllers\Auth\AuthController@register` | `/api/v1/auth/register` · `register` | web, Illuminate\Routing\Middleware\ThrottleRequests:5,1 | Ứng viên API/Rust |
| POST `/reset-password` | `App\Http\Controllers\Auth\AccountSecurityController@reset` | — | web, Illuminate\Routing\Middleware\ThrottleRequests:5,1 | Chưa có đối chiếu |
| GET/HEAD `/reset-password/{token}` | `App\Http\Controllers\Auth\AccountSecurityController@resetForm` | — | web, Illuminate\Routing\Middleware\ThrottleRequests:5,1 | Chưa có đối chiếu |
| GET/HEAD `/resources/{publicId}/download` | `App\Http\Controllers\ResourceDownloadController@download` | — | web, Authenticate, EnsureUserIsActive | Chưa có đối chiếu |
| GET/HEAD `/resources/{publicId}/preview` | `App\Http\Controllers\ResourceDownloadController@preview` | — | web, Authenticate, EnsureUserIsActive | Chưa có đối chiếu |
| GET/HEAD `/robots.txt` | `App\Http\Controllers\PublicPageController@robots` | `/robots.txt` · `robots_txt` | web | Khớp đường dẫn Axum |
| GET/HEAD `/sanctum/csrf-cookie` | `Laravel\Sanctum\Http\Controllers\CsrfCookieController@show` | — | web | Hạ tầng Laravel |
| GET/HEAD `/sitemap.xml` | `App\Http\Controllers\PublicPageController@sitemap` | `/sitemap.xml` · `sitemap_xml` | web | Khớp đường dẫn Axum |
| GET/HEAD `/storage/{path}` | `Closure` | — | — | Hạ tầng Laravel |
| PUT `/storage/{path}` | `Closure` | — | — | Hạ tầng Laravel |
| GET/HEAD `/student/account` | `App\Livewire\Student\Account` | `/student/account` · `StudentAccountView` | web, Authenticate, EnsureUserIsActive, RequireWorkspaceRole:student | Khớp đường dẫn Vue |
| GET/HEAD `/student/assignments` | `Closure` | `/student/assignments` · `StudentAssignmentsView` | web, Authenticate:web, EnsureUserIsActive, Illuminate\Routing\Middleware\ThrottleRequests:60,1 | Khớp đường dẫn Vue |
| GET/HEAD `/student/attempts/{attempt}/media/{asset}` | `App\Http\Controllers\QuizMediaController@attempt` | — | web, Authenticate, EnsureUserIsActive, RequireWorkspaceRole:student | Chưa có đối chiếu |
| GET/HEAD `/student/classes/{publicId}` | `App\Livewire\Student\ClassView` | `/student/classes/:publicId` · `ClassDetailView` | web, Authenticate, EnsureUserIsActive, RequireWorkspaceRole:student | Khớp đường dẫn Vue |
| GET/HEAD `/student/dashboard` | `App\Livewire\Student\Dashboard` | `/student/dashboard` · `DashboardView` | web, Authenticate, EnsureUserIsActive, RequireWorkspaceRole:student | Khớp đường dẫn Vue |
| GET/HEAD `/student/join-class` | `App\Livewire\Student\JoinClass` | `/student/join-class` · `JoinClassView` | web, Authenticate, EnsureUserIsActive, RequireWorkspaceRole:student | Khớp đường dẫn Vue |
| GET/HEAD `/student/quiz/{publicId}` | `App\Livewire\Student\QuizPlayer` | `/student/quiz/:publicId` · `QuizPlayerView` | web, Authenticate, EnsureUserIsActive, RequireWorkspaceRole:student | Khớp đường dẫn Vue |
| GET/HEAD `/support` | `App\Http\Controllers\PublicPageController@support` | `/support` · `PublicTopicView` | web | Khớp đường dẫn Vue |
| GET/HEAD `/teacher/assignments` | `App\Livewire\Teacher\AssignmentManager` | `/teacher/assignments` · `TeacherAssignmentsView` | web, Authenticate, EnsureUserIsActive, RequireWorkspaceRole:teacher, EnsureTeacherGoogleDriveConnected | Khớp đường dẫn Vue |
| GET/HEAD `/teacher/classes` | `App\Livewire\Teacher\ClassList` | `/teacher/classes` · `TeacherClassesView` | web, Authenticate, EnsureUserIsActive, RequireWorkspaceRole:teacher, EnsureTeacherGoogleDriveConnected | Khớp đường dẫn Vue |
| GET/HEAD `/teacher/classes/{publicId}` | `App\Livewire\Teacher\ClassDetail` | `/teacher/classes/:publicId` · `ClassDetailView` | web, Authenticate, EnsureUserIsActive, RequireWorkspaceRole:teacher, EnsureTeacherGoogleDriveConnected, EnsureClassroomWorkspaceContext | Khớp đường dẫn Vue |
| GET/HEAD `/teacher/classes/{publicId}/comments-data` | `App\Http\Controllers\Teacher\StudentCommentController@index` | — | web, Authenticate, EnsureUserIsActive, RequireWorkspaceRole:teacher, EnsureTeacherGoogleDriveConnected, EnsureClassroomWorkspaceContext | Chưa có đối chiếu |
| POST `/teacher/classes/{publicId}/comments/bulk` | `App\Http\Controllers\Teacher\StudentCommentController@saveBulk` | — | web, Authenticate, EnsureUserIsActive, RequireWorkspaceRole:teacher, EnsureTeacherGoogleDriveConnected, EnsureClassroomWorkspaceContext | Chưa có đối chiếu |
| POST `/teacher/classes/{publicId}/comments/save` | `App\Http\Controllers\Teacher\StudentCommentController@saveSingle` | — | web, Authenticate, EnsureUserIsActive, RequireWorkspaceRole:teacher, EnsureTeacherGoogleDriveConnected, EnsureClassroomWorkspaceContext | Chưa có đối chiếu |
| GET/HEAD `/teacher/classes/{publicId}/comments/{studentPublicId}/history` | `App\Http\Controllers\Teacher\StudentCommentController@history` | — | web, Authenticate, EnsureUserIsActive, RequireWorkspaceRole:teacher, EnsureTeacherGoogleDriveConnected, EnsureClassroomWorkspaceContext | Chưa có đối chiếu |
| GET/HEAD `/teacher/classes/{publicId}/invite` | `App\Http\Controllers\Teacher\TeacherClassInviteController@show` | — | web, Authenticate, EnsureUserIsActive, RequireWorkspaceRole:teacher, EnsureTeacherGoogleDriveConnected, EnsureClassroomWorkspaceContext | Chưa có đối chiếu |
| POST `/teacher/classes/{publicId}/invite` | `App\Http\Controllers\Teacher\TeacherClassInviteController@update` | — | web, Authenticate, EnsureUserIsActive, RequireWorkspaceRole:teacher, EnsureTeacherGoogleDriveConnected, EnsureClassroomWorkspaceContext | Chưa có đối chiếu |
| POST `/teacher/classes/{publicId}/invite/regenerate` | `App\Http\Controllers\Teacher\TeacherClassInviteController@regenerate` | — | web, Authenticate, EnsureUserIsActive, RequireWorkspaceRole:teacher, EnsureTeacherGoogleDriveConnected, EnsureClassroomWorkspaceContext | Chưa có đối chiếu |
| GET/HEAD `/teacher/classes/{publicId}/join-requests` | `App\Http\Controllers\Teacher\TeacherClassInviteController@listRequests` | — | web, Authenticate, EnsureUserIsActive, RequireWorkspaceRole:teacher, EnsureTeacherGoogleDriveConnected, EnsureClassroomWorkspaceContext | Chưa có đối chiếu |
| POST `/teacher/classes/{publicId}/join-requests/{requestId}/approve` | `App\Http\Controllers\Teacher\TeacherClassInviteController@approveRequest` | — | web, Authenticate, EnsureUserIsActive, RequireWorkspaceRole:teacher, EnsureTeacherGoogleDriveConnected, EnsureClassroomWorkspaceContext | Chưa có đối chiếu |
| POST `/teacher/classes/{publicId}/join-requests/{requestId}/reject` | `App\Http\Controllers\Teacher\TeacherClassInviteController@rejectRequest` | — | web, Authenticate, EnsureUserIsActive, RequireWorkspaceRole:teacher, EnsureTeacherGoogleDriveConnected, EnsureClassroomWorkspaceContext | Chưa có đối chiếu |
| GET/HEAD `/teacher/connect-google-drive` | `App\Livewire\Teacher\ConnectGoogleDrive` | `/teacher/connect-google-drive` · `TeacherDriveView` | web, Authenticate, EnsureUserIsActive, RequireWorkspaceRole:teacher, EnsureTeacherGoogleDriveConnected | Khớp đường dẫn Vue |
| GET/HEAD `/teacher/content` | `App\Livewire\Teacher\ContentLibrary` | `/teacher/content` · `TeacherContentView` | web, Authenticate, EnsureUserIsActive, RequireWorkspaceRole:teacher, EnsureTeacherGoogleDriveConnected | Khớp đường dẫn Vue |
| GET/HEAD `/teacher/content/lessons/{publicId}/attachments/{index}` | `App\Http\Controllers\Teacher\TeacherContentAttachmentController@download` | — | web, Authenticate, EnsureUserIsActive, RequireWorkspaceRole:teacher, EnsureTeacherGoogleDriveConnected | Chưa có đối chiếu |
| GET/HEAD `/teacher/content/lessons/{publicId}/attachments/{index}/preview` | `App\Http\Controllers\Teacher\TeacherContentAttachmentController@preview` | — | web, Authenticate, EnsureUserIsActive, RequireWorkspaceRole:teacher, EnsureTeacherGoogleDriveConnected | Chưa có đối chiếu |
| GET/HEAD `/teacher/dashboard` | `App\Livewire\Teacher\Dashboard` | `/teacher/dashboard` · `DashboardView` | web, Authenticate, EnsureUserIsActive, RequireWorkspaceRole:teacher, EnsureTeacherGoogleDriveConnected | Khớp đường dẫn Vue |
| GET/HEAD `/teacher/exam-import` | `App\Livewire\Teacher\SmartExamImport` | `/teacher/exam-import` · `TeacherExamImportView` | web, Authenticate, EnsureUserIsActive, RequireWorkspaceRole:teacher, EnsureTeacherGoogleDriveConnected | Khớp đường dẫn Vue |
| GET/HEAD `/teacher/exam-import/templates/{format}` | `App\Http\Controllers\ExamImportController@download` | — | web, Authenticate, EnsureUserIsActive, RequireWorkspaceRole:teacher, EnsureTeacherGoogleDriveConnected | Chưa có đối chiếu |
| GET/HEAD `/teacher/exam-import/{publicId}/source` | `App\Http\Controllers\ExamImportController@source` | — | web, Authenticate, EnsureUserIsActive, RequireWorkspaceRole:teacher, EnsureTeacherGoogleDriveConnected | Chưa có đối chiếu |
| GET/HEAD `/teacher/questions` | `App\Livewire\Teacher\QuestionBankManager` | `/teacher/questions` · `TeacherQuestionsView` | web, Authenticate, EnsureUserIsActive, RequireWorkspaceRole:teacher, EnsureTeacherGoogleDriveConnected | Khớp đường dẫn Vue |
| GET/HEAD `/teacher/questions/{question}/media/{asset}` | `App\Http\Controllers\QuizMediaController@question` | — | web, Authenticate, EnsureUserIsActive, RequireWorkspaceRole:teacher, EnsureTeacherGoogleDriveConnected | Chưa có đối chiếu |
| GET/HEAD `/teacher/quizzes` | `App\Livewire\Teacher\QuizManager` | `/teacher/quizzes` · `TeacherQuizzesView` | web, Authenticate, EnsureUserIsActive, RequireWorkspaceRole:teacher, EnsureTeacherGoogleDriveConnected | Khớp đường dẫn Vue |
| GET/HEAD `/teacher/quizzes/{publicId}/analytics` | `App\Livewire\Teacher\QuizAnalytics` | `/teacher/quizzes/:publicId/analytics` · `TeacherQuizAnalyticsView` | web, Authenticate, EnsureUserIsActive, RequireWorkspaceRole:teacher, EnsureTeacherGoogleDriveConnected | Khớp đường dẫn Vue |
| GET/HEAD `/teacher/settings` | `App\Livewire\Teacher\Settings` | `/teacher/settings` · `TeacherSettingsView` | web, Authenticate, EnsureUserIsActive, RequireWorkspaceRole:teacher, EnsureTeacherGoogleDriveConnected | Khớp đường dẫn Vue |
| GET/HEAD `/teacher/subscription` | `App\Livewire\Teacher\SubscriptionView` | `/teacher/subscription` · `TeacherSubscriptionView` | web, Authenticate, EnsureUserIsActive, RequireWorkspaceRole:teacher, EnsureTeacherGoogleDriveConnected | Khớp đường dẫn Vue |
| GET/HEAD `/terms-of-service` | `App\Http\Controllers\PublicPageController@termsOfService` | `/terms-of-service` · `LegalView` | web | Khớp đường dẫn Vue |
| GET/HEAD `/tinh-nang` | `App\Http\Controllers\PublicPageController@features` | `/tinh-nang` · `PublicTopicView` | web | Khớp đường dẫn Vue |
| GET/HEAD `/trung-tam-giao-duc` | `App\Http\Controllers\PublicPageController@centers` | `/trung-tam-giao-duc` · `PublicTopicView` | web | Khớp đường dẫn Vue |
| GET/HEAD `/up` | `Closure` | `/up` · `health_live` | — | Khớp đường dẫn Axum |
| GET/HEAD `/workspaces` | `App\Http\Controllers\WorkspaceController@index` | — | web, Authenticate, EnsureUserIsActive | Chưa có đối chiếu |
| POST `/workspaces/{publicId}/activate-teacher` | `App\Http\Controllers\WorkspaceController@activateTeacher` | — | web, Authenticate, EnsureUserIsActive | Chưa có đối chiếu |
| POST `/workspaces/{publicId}/role` | `App\Http\Controllers\WorkspaceController@role` | — | web, Authenticate, EnsureUserIsActive | Chưa có đối chiếu |
| POST `/workspaces/{publicId}/switch` | `App\Http\Controllers\WorkspaceController@switch` | — | web, Authenticate, EnsureUserIsActive | Chưa có đối chiếu |

## Khai báo Axum nhận diện được

| Phương thức | Route | Handler | Tệp |
|---|---|---|---|
| DELETE | `/api/v1/assignments/{public_id}` | `delete_assignment` | `backend/src/modules/assignments/mod.rs` |
| DELETE | `/api/v1/domains/{public_id}` | `delete_domain` | `backend/src/modules/tenants/mod.rs` |
| DELETE | `/api/v1/files/{public_id}` | `delete_teacher_file` | `backend/src/modules/resources/storage.rs` |
| DELETE | `/api/v1/questions/{public_id}` | `delete_question` | `backend/src/modules/question_bank/mod.rs` |
| DELETE | `/api/v1/quizzes/{public_id}` | `delete_quiz` | `backend/src/modules/examinations/mod.rs` |
| GET | `/api/public/classes/{token}` | `get_public_invitation` | `backend/src/modules/public_pages/mod.rs` |
| GET | `/api/v1/account/security` | `get_account_security` | `backend/src/modules/auth/security_profile.rs` |
| GET | `/api/v1/admin/administrators` | `list_administrators` | `backend/src/modules/administration/admin_extra.rs` |
| GET | `/api/v1/admin/analytics` | `admin_analytics` | `backend/src/modules/administration/admin_extra.rs` |
| GET | `/api/v1/admin/audit-logs` | `list_audit_logs` | `backend/src/modules/administration/mod.rs` |
| GET | `/api/v1/admin/dashboard` | `admin_dashboard` | `backend/src/modules/administration/mod.rs` |
| GET | `/api/v1/admin/deployments` | `list_deployments` | `backend/src/modules/administration/mod.rs` |
| GET | `/api/v1/admin/export/payments` | `export_payments_csv` | `backend/src/modules/administration/admin_extra.rs` |
| GET | `/api/v1/admin/export/revenue` | `export_revenue_csv` | `backend/src/modules/administration/admin_extra.rs` |
| GET | `/api/v1/admin/export/subscriptions` | `export_subscriptions_csv` | `backend/src/modules/administration/admin_extra.rs` |
| GET | `/api/v1/admin/export/teachers` | `export_teachers_csv` | `backend/src/modules/administration/mod.rs` |
| GET | `/api/v1/admin/orders` | `list_admin_orders` | `backend/src/modules/administration/admin_extra.rs` |
| GET | `/api/v1/admin/payments` | `list_admin_payments` | `backend/src/modules/administration/admin_extra.rs` |
| GET | `/api/v1/admin/plans` | `list_admin_plans` | `backend/src/modules/administration/admin_extra.rs` |
| GET | `/api/v1/admin/revenue` | `revenue_summary` | `backend/src/modules/administration/admin_extra.rs` |
| GET | `/api/v1/admin/subscriptions` | `list_admin_subscriptions` | `backend/src/modules/administration/admin_extra.rs` |
| GET | `/api/v1/admin/teachers` | `list_teachers` | `backend/src/modules/administration/mod.rs` |
| GET | `/api/v1/admin/tenants` | `list_tenants` | `backend/src/modules/administration/mod.rs` |
| GET | `/api/v1/assignment-publications/{public_id}/submissions` | `publications::list_submissions` | `backend/src/modules/assignments/mod.rs` |
| GET | `/api/v1/assignments` | `list_assignments` | `backend/src/modules/assignments/mod.rs` |
| GET | `/api/v1/assignments/{public_id}/publications` | `publications::list_publications` | `backend/src/modules/assignments/mod.rs` |
| GET | `/api/v1/attempts` | `list_my_attempts` | `backend/src/modules/examinations/extra.rs` |
| GET | `/api/v1/attempts/{attempt_public_id}/review` | `review_attempt` | `backend/src/modules/examinations/extra.rs` |
| GET | `/api/v1/auth/exchange` | `exchange_tenant_sso_token` | `backend/src/integrations/google_auth/mod.rs` |
| GET | `/api/v1/auth/google/url` | `google_login_url` | `backend/src/integrations/google_auth/mod.rs` |
| GET | `/api/v1/auth/session` | `session_info` | `backend/src/modules/auth/mod.rs` |
| GET | `/api/v1/avatars/{public_id}` | `serve_avatar` | `backend/src/modules/auth/security_profile.rs` |
| GET | `/api/v1/classes` | `list_classes` | `backend/src/modules/classrooms/mod.rs` |
| GET | `/api/v1/classes/{class_public_id}/feed` | `list_class_feed` | `backend/src/modules/resources/mod.rs` |
| GET | `/api/v1/classes/{class_public_id}/gradebook` | `class_gradebook` | `backend/src/modules/roadmaps/mod.rs` |
| GET | `/api/v1/classes/{class_public_id}/materials` | `list_class_materials` | `backend/src/modules/resources/storage.rs` |
| GET | `/api/v1/classes/{class_public_id}/roadmap` | `list_roadmap_phases` | `backend/src/modules/roadmaps/mod.rs` |
| GET | `/api/v1/classes/{class_public_id}/roadmap/my-progress` | `student_my_roadmap_progress` | `backend/src/modules/roadmaps/mod.rs` |
| GET | `/api/v1/classes/{public_id}` | `show_class` | `backend/src/modules/classrooms/mod.rs` |
| GET | `/api/v1/classes/{public_id}/comments` | `list_student_comments` | `backend/src/modules/classrooms/extra.rs` |
| GET | `/api/v1/classes/{public_id}/invite` | `get_invitation` | `backend/src/modules/classrooms/extra.rs` |
| GET | `/api/v1/classes/{public_id}/join-requests` | `list_join_requests` | `backend/src/modules/classrooms/extra.rs` |
| GET | `/api/v1/classes/{public_id}/learning-summary` | `class_learning_summary` | `backend/src/modules/classrooms/extra.rs` |
| GET | `/api/v1/classes/{public_id}/members` | `list_members` | `backend/src/modules/classrooms/mod.rs` |
| GET | `/api/v1/dashboard` | `unified_dashboard` | `backend/src/modules/classrooms/extra.rs` |
| GET | `/api/v1/domains` | `list_domains` | `backend/src/modules/tenants/mod.rs` |
| GET | `/api/v1/exam-imports` | `list_exam_imports` | `backend/src/modules/question_bank/mod.rs` |
| GET | `/api/v1/exam-imports/{public_id}` | `show_exam_import` | `backend/src/modules/question_bank/mod.rs` |
| GET | `/api/v1/files` | `list_teacher_files` | `backend/src/modules/resources/storage.rs` |
| GET | `/api/v1/files/{public_id}/download` | `download_file` | `backend/src/modules/resources/storage.rs` |
| GET | `/api/v1/google-drive/auth-url` | `drive_auth_url` | `backend/src/integrations/google_drive/mod.rs` |
| GET | `/api/v1/google-drive/status` | `drive_status` | `backend/src/integrations/google_drive/mod.rs` |
| GET | `/api/v1/learning/assignments` | `publications::list_student_assignments` | `backend/src/modules/assignments/mod.rs` |
| GET | `/api/v1/learning/results` | `learning_results_overview` | `backend/src/modules/classrooms/extra.rs` |
| GET | `/api/v1/learning/results/{class_public_id}` | `learning_results_by_class` | `backend/src/modules/classrooms/extra.rs` |
| GET | `/api/v1/lessons` | `list_lessons` | `backend/src/modules/resources/mod.rs` |
| GET | `/api/v1/me` | `me` | `backend/src/modules/auth/mod.rs` |
| GET | `/api/v1/notifications` | `list_notifications` | `backend/src/modules/notifications/mod.rs` |
| GET | `/api/v1/notifications/push-config` | `push_config` | `backend/src/modules/notifications/mod.rs` |
| GET | `/api/v1/notifications/unread-count` | `unread_count` | `backend/src/modules/notifications/mod.rs` |
| GET | `/api/v1/packages` | `list_packages` | `backend/src/modules/billing/mod.rs` |
| GET | `/api/v1/question-banks` | `list_banks` | `backend/src/modules/question_bank/mod.rs` |
| GET | `/api/v1/question-groups` | `list_groups` | `backend/src/modules/question_bank/mod.rs` |
| GET | `/api/v1/questions` | `list_questions` | `backend/src/modules/question_bank/mod.rs` |
| GET | `/api/v1/quiz-assignments` | `extra::list_quiz_assignments` | `backend/src/modules/examinations/mod.rs` |
| GET | `/api/v1/quiz-assignments/{public_id}/overrides` | `list_overrides` | `backend/src/modules/examinations/extra.rs` |
| GET | `/api/v1/quizzes` | `list_quizzes` | `backend/src/modules/examinations/mod.rs` |
| GET | `/api/v1/quizzes/{public_id}/analytics` | `quiz_analytics` | `backend/src/modules/examinations/extra.rs` |
| GET | `/api/v1/resources` | `list_resources` | `backend/src/modules/resources/storage.rs` |
| GET | `/api/v1/schedules` | `student_weekly_schedules` | `backend/src/modules/roadmaps/mod.rs` |
| GET | `/api/v1/subscription` | `current_subscription` | `backend/src/modules/billing/mod.rs` |
| GET | `/api/v1/workspaces` | `list_workspaces` | `backend/src/modules/auth/mod.rs` |
| GET | `/app` | `pwa_launch_gateway` | `backend/src/modules/public_pages/mod.rs` |
| GET | `/health/live` | `health_live` | `backend/src/app.rs` |
| GET | `/health/ready` | `health_ready` | `backend/src/app.rs` |
| GET | `/llms-full.txt` | `llms_full_txt` | `backend/src/modules/public_pages/mod.rs` |
| GET | `/llms.txt` | `llms_txt` | `backend/src/modules/public_pages/mod.rs` |
| GET | `/manifest.webmanifest` | `manifest` | `backend/src/modules/tenants/mod.rs` |
| GET | `/metrics` | `metrics_handler` | `backend/src/app.rs` |
| GET | `/robots.txt` | `robots_txt` | `backend/src/modules/public_pages/mod.rs` |
| GET | `/sitemap.xml` | `sitemap_xml` | `backend/src/modules/public_pages/mod.rs` |
| GET | `/up` | `health_live` | `backend/src/app.rs` |
| PATCH | `/api/v1/classes/{public_id}` | `update_class` | `backend/src/modules/classrooms/extra.rs` |
| PATCH | `/api/v1/me/name` | `update_profile_name` | `backend/src/modules/auth/security_profile.rs` |
| POST | `/api/classes/{token}/join` | `join_by_invitation` | `backend/src/modules/public_pages/mod.rs` |
| POST | `/api/v1/account/security/password` | `change_account_password` | `backend/src/modules/auth/security_profile.rs` |
| POST | `/api/v1/account/security/recovery-code` | `regenerate_recovery_code` | `backend/src/modules/auth/security_profile.rs` |
| POST | `/api/v1/admin/administrators` | `assign_administrator` | `backend/src/modules/administration/admin_extra.rs` |
| POST | `/api/v1/admin/login` | `admin_login` | `backend/src/modules/auth/security_profile.rs` |
| POST | `/api/v1/admin/notifications` | `broadcast_notification` | `backend/src/modules/administration/admin_extra.rs` |
| POST | `/api/v1/admin/orders/{public_id}/approve` | `approve_order` | `backend/src/modules/administration/mod.rs` |
| POST | `/api/v1/admin/orders/{public_id}/reject` | `reject_admin_order` | `backend/src/modules/administration/admin_extra.rs` |
| POST | `/api/v1/admin/plans` | `upsert_admin_plan` | `backend/src/modules/administration/admin_extra.rs` |
| POST | `/api/v1/assignments` | `create_assignment` | `backend/src/modules/assignments/mod.rs` |
| POST | `/api/v1/assignments/{public_id}/publications` | `publications::publish` | `backend/src/modules/assignments/mod.rs` |
| POST | `/api/v1/assignments/{publication_public_id}/submissions/upload` | `upload_submission_file` | `backend/src/modules/resources/storage.rs` |
| POST | `/api/v1/attempts/start/{assignment_public_id}` | `start_attempt` | `backend/src/modules/examinations/mod.rs` |
| POST | `/api/v1/attempts/{attempt_public_id}/adjust-score` | `adjust_attempt_score` | `backend/src/modules/examinations/mod.rs` |
| POST | `/api/v1/attempts/{attempt_public_id}/answers` | `save_answer` | `backend/src/modules/examinations/mod.rs` |
| POST | `/api/v1/attempts/{attempt_public_id}/submit` | `submit_attempt` | `backend/src/modules/examinations/mod.rs` |
| POST | `/api/v1/auth/forgot-password` | `forgot_password` | `backend/src/modules/auth/security_profile.rs` |
| POST | `/api/v1/auth/google/callback` | `google_callback` | `backend/src/integrations/google_auth/mod.rs` |
| POST | `/api/v1/auth/login` | `login` | `backend/src/modules/auth/mod.rs` |
| POST | `/api/v1/auth/logout` | `logout` | `backend/src/modules/auth/mod.rs` |
| POST | `/api/v1/auth/recover-account` | `recover_account_offline` | `backend/src/modules/auth/security_profile.rs` |
| POST | `/api/v1/auth/register` | `register` | `backend/src/modules/auth/mod.rs` |
| POST | `/api/v1/auth/reset-password` | `reset_password` | `backend/src/modules/auth/security_profile.rs` |
| POST | `/api/v1/classes` | `create_class` | `backend/src/modules/classrooms/mod.rs` |
| POST | `/api/v1/classes/join` | `join_class` | `backend/src/modules/classrooms/mod.rs` |
| POST | `/api/v1/classes/{class_public_id}/feed` | `create_class_post` | `backend/src/modules/resources/mod.rs` |
| POST | `/api/v1/classes/{class_public_id}/lessons/{lesson_pub}/publish` | `publish_lesson` | `backend/src/modules/resources/storage.rs` |
| POST | `/api/v1/classes/{class_public_id}/resources/{res_pub}/publish` | `publish_resource` | `backend/src/modules/resources/storage.rs` |
| POST | `/api/v1/classes/{class_public_id}/roadmap` | `create_roadmap_phase` | `backend/src/modules/roadmaps/mod.rs` |
| POST | `/api/v1/classes/{class_public_id}/roadmap/sub-items/{sub_item_public_id}/evaluate` | `evaluate_sub_item` | `backend/src/modules/roadmaps/mod.rs` |
| POST | `/api/v1/classes/{public_id}/archive` | `archive_class` | `backend/src/modules/classrooms/extra.rs` |
| POST | `/api/v1/classes/{public_id}/comments` | `create_student_comment` | `backend/src/modules/classrooms/extra.rs` |
| POST | `/api/v1/classes/{public_id}/invite/regenerate` | `regenerate_invitation` | `backend/src/modules/classrooms/extra.rs` |
| POST | `/api/v1/classes/{public_id}/join-requests/{req_pub}/approve` | `approve_join_request` | `backend/src/modules/classrooms/extra.rs` |
| POST | `/api/v1/classes/{public_id}/join-requests/{req_pub}/reject` | `reject_join_request` | `backend/src/modules/classrooms/extra.rs` |
| POST | `/api/v1/classes/{public_id}/unarchive` | `unarchive_class` | `backend/src/modules/classrooms/extra.rs` |
| POST | `/api/v1/domains` | `add_domain` | `backend/src/modules/tenants/mod.rs` |
| POST | `/api/v1/domains/{public_id}/verify` | `verify_domain` | `backend/src/modules/tenants/mod.rs` |
| POST | `/api/v1/exam-imports` | `stage_exam_import` | `backend/src/modules/question_bank/mod.rs` |
| POST | `/api/v1/exam-imports/upload` | `upload_exam_import` | `backend/src/modules/question_bank/mod.rs` |
| POST | `/api/v1/exam-imports/{public_id}/commit` | `commit_exam_import` | `backend/src/modules/question_bank/mod.rs` |
| POST | `/api/v1/files/upload` | `upload_teacher_file` | `backend/src/modules/resources/storage.rs` |
| POST | `/api/v1/google-drive/callback` | `drive_callback` | `backend/src/integrations/google_drive/mod.rs` |
| POST | `/api/v1/google-drive/disconnect` | `drive_disconnect` | `backend/src/integrations/google_drive/mod.rs` |
| POST | `/api/v1/lessons` | `create_lesson` | `backend/src/modules/resources/mod.rs` |
| POST | `/api/v1/me/avatar` | `upload_avatar` | `backend/src/modules/auth/security_profile.rs` |
| POST | `/api/v1/notifications/push-subscribe` | `push_subscribe` | `backend/src/modules/notifications/mod.rs` |
| POST | `/api/v1/notifications/push-unsubscribe` | `push_unsubscribe` | `backend/src/modules/notifications/mod.rs` |
| POST | `/api/v1/notifications/read-all` | `mark_all_read` | `backend/src/modules/notifications/mod.rs` |
| POST | `/api/v1/notifications/{public_id}/read` | `mark_read` | `backend/src/modules/notifications/mod.rs` |
| POST | `/api/v1/onboarding` | `complete_onboarding` | `backend/src/modules/auth/security_profile.rs` |
| POST | `/api/v1/orders` | `create_order` | `backend/src/modules/billing/mod.rs` |
| POST | `/api/v1/question-banks` | `create_bank` | `backend/src/modules/question_bank/mod.rs` |
| POST | `/api/v1/question-groups` | `create_group` | `backend/src/modules/question_bank/mod.rs` |
| POST | `/api/v1/questions` | `create_question` | `backend/src/modules/question_bank/mod.rs` |
| POST | `/api/v1/quiz-assignments` | `assign_quiz` | `backend/src/modules/examinations/mod.rs` |
| POST | `/api/v1/quiz-assignments/{public_id}/overrides` | `upsert_override` | `backend/src/modules/examinations/extra.rs` |
| POST | `/api/v1/quizzes` | `create_quiz` | `backend/src/modules/examinations/mod.rs` |
| POST | `/api/v1/resources` | `create_resource` | `backend/src/modules/resources/storage.rs` |
| POST | `/api/v1/submissions/{publication_public_id}` | `submit_assignment` | `backend/src/modules/assignments/mod.rs` |
| POST | `/api/v1/submissions/{submission_public_id}/grade` | `grade_submission` | `backend/src/modules/assignments/mod.rs` |
| POST | `/api/v1/submissions/{submission_public_id}/retract` | `retract_submission` | `backend/src/modules/assignments/mod.rs` |
| POST | `/api/v1/workspaces/{public_id}/role` | `switch_role` | `backend/src/modules/auth/mod.rs` |
| POST | `/api/v1/workspaces/{public_id}/switch` | `switch_workspace` | `backend/src/modules/auth/mod.rs` |
| PUT | `/api/v1/exam-imports/{public_id}` | `update_exam_import` | `backend/src/modules/question_bank/mod.rs` |

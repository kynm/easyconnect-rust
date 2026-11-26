# Đối chiếu phân quyền

Mỗi dòng trong [bản đồ route](route-mapping.md) ghi middleware Laravel thực tế. Axum áp dụng phân quyền qua extractor `AuthContext`, guard theo vai trò và điều kiện truy vấn từng module. Đối chiếu cùng đường dẫn chỉ là bước tìm entry point.

| Nhóm | Laravel | Rust và bằng chứng |
|---|---|---|
| Khách | Trang công khai, lời mời và hành trình xác thực | Kiểm tra guest UI và gateway PWA. Quyền các hành động OAuth theo tenant cần sandbox. |
| Giáo viên | `active.user`, `workspace.role:teacher`, `teacher.drive`, policy chủ sở hữu hoặc được chia sẻ | Test lớp xác nhận thao tác hợp lệ theo phạm vi và từ chối truy cập chéo. Cần xác minh đồng giáo viên, tùy chọn Drive và quota theo workspace. |
| Học sinh | `active.user`, `workspace.role:student`, policy thành viên và chỉ định cho từng bài | Test staging bao phủ tham gia, bài tập chỉ định và lượt thi. Cần đối chứng quyền đọc tệp, bài tự luận, lịch sử điểm và từng dạng câu. |
| Quản trị | `admin.auth`, phân quyền chuyên biệt cho super admin, admin, tài chính, hỗ trợ và người xem | Đã ghi nhận handler quản trị. Ma trận quyền thực tế theo từng vai trò và mutation còn chờ. |
| Tenant | Kiểm tra tên miền, workspace, thành viên và owner | Việc thu thập fixture gốc dùng localhost. Vai trò và ranh giới giữa các domain sandbox còn chờ. |

Các route và dữ liệu công khai dùng ULID trong trường hợp có khóa nghiệp vụ. Rà soát tĩnh phát hiện một ngoại lệ trong DTO đáp án của lượt thi hiện tại. Xem [sổ vấn đề](unresolved-issues.md).

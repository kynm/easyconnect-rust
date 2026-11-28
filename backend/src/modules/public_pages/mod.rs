use crate::app::AppState;
use crate::error::{AppError, AppResult};
use crate::modules::auth::AuthContext;
use crate::shared::{ApiResponse, new_public_id};
use axum::Json;
use axum::Router;
use axum::extract::{Path, State};
use axum::http::header::{CACHE_CONTROL, CONTENT_TYPE, LOCATION, VARY};
use axum::http::{HeaderValue, StatusCode};
use axum::response::IntoResponse;
use axum::routing::{get, post};
use serde::Serialize;
use serde_json::json;
use sha2::{Digest, Sha256};
use sqlx::FromRow;

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/app", get(pwa_launch_gateway))
        .route("/robots.txt", get(robots_txt))
        .route("/sitemap.xml", get(sitemap_xml))
        .route("/llms.txt", get(llms_txt))
        .route("/llms-full.txt", get(llms_full_txt))
        .route("/api/public/classes/{token}", get(get_public_invitation))
        .route("/api/classes/{token}/join", post(join_by_invitation))
}

/// Smart PWA Launch Gateway (`/app`): redirects authenticated users to their active workspace dashboard.
async fn pwa_launch_gateway(auth: Option<AuthContext>) -> impl IntoResponse {
    let target = match auth {
        Some(ctx) => {
            if ctx
                .active_workspace_role
                .as_deref()
                .unwrap_or("")
                .eq_ignore_ascii_case("teacher")
            {
                "/teacher/dashboard"
            } else {
                "/student/dashboard"
            }
        }
        None => "/login",
    };

    (
        StatusCode::FOUND,
        [(LOCATION, HeaderValue::from_static(target))],
    )
}

#[derive(Debug, Serialize)]
pub struct PublicInvitationInfo {
    pub class_public_id: String,
    pub class_name: String,
    pub subject: Option<String>,
    pub grade: Option<String>,
    pub school_year: Option<String>,
    pub description: Option<String>,
    pub teacher_name: String,
    pub approval_mode: String,
    pub is_archived: bool,
    pub is_expired: bool,
    pub is_full: bool,
    pub active_members_count: i64,
    pub max_members: Option<u32>,
    pub schedules: Vec<PublicScheduleRow>,
    pub roadmaps: Vec<PublicRoadmapRow>,
}

#[derive(Debug, Serialize, FromRow)]
pub struct PublicScheduleRow {
    pub day_of_week: i8,
    pub start_time: String,
    pub end_time: String,
    pub room: Option<String>,
}

#[derive(Debug, Serialize, FromRow)]
pub struct PublicRoadmapRow {
    pub title: String,
    pub note: Option<String>,
    pub expected_completion_date: Option<chrono::NaiveDate>,
}

/// Public class invitation details (EC-CLASS-005 & EC-CLASS-006: never leaks student roster or internal IDs).
async fn get_public_invitation(
    State(state): State<AppState>,
    Path(token): Path<String>,
) -> AppResult<Json<ApiResponse<PublicInvitationInfo>>> {
    if token.trim().len() < 12 {
        return Err(AppError::NotFound(
            "Liên kết tham gia lớp học không hợp lệ hoặc đã hết hạn.".to_string(),
        ));
    }

    let token_hash = hex::encode(Sha256::digest(token.trim().as_bytes()));

    #[derive(FromRow)]
    struct InviteRow {
        class_id: u64,
        is_active: i8,
        approval_mode: String,
        expires_at: Option<chrono::DateTime<chrono::Utc>>,
        max_members: Option<u32>,
        class_public_id: String,
        class_name: String,
        subject: Option<String>,
        grade: Option<String>,
        school_year: Option<String>,
        description: Option<String>,
        class_status: String,
        public_roadmap: i8,
        teacher_name: String,
    }

    let inv = sqlx::query_as::<_, InviteRow>(
        "SELECT ci.class_id, ci.is_active, ci.approval_mode, ci.expires_at, ci.max_members,
                c.public_id AS class_public_id, c.name AS class_name, c.subject, c.grade, c.school_year,
                c.description, c.status AS class_status, c.public_roadmap, u.name AS teacher_name
         FROM class_invitations ci
         JOIN classes c ON c.id = ci.class_id
         JOIN users u ON u.id = c.owner_teacher_id
         WHERE ci.token_hash = ? LIMIT 1",
    )
    .bind(&token_hash)
    .fetch_optional(&state.db)
    .await?
    .ok_or_else(|| {
        AppError::NotFound("Liên kết tham gia lớp học không tồn tại hoặc đã bị vô hiệu.".to_string())
    })?;

    if inv.is_active == 0 {
        return Err(AppError::NotFound(
            "Liên kết tham gia lớp học này đã bị vô hiệu hóa.".to_string(),
        ));
    }

    let active_members_count: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM class_members WHERE class_id = ? AND status = 'ACTIVE'",
    )
    .bind(inv.class_id)
    .fetch_one(&state.db)
    .await?;

    let is_expired = inv.expires_at.is_some_and(|exp| chrono::Utc::now() > exp);
    let is_archived = inv.class_status.eq_ignore_ascii_case("ARCHIVED");
    let is_full = inv
        .max_members
        .is_some_and(|max| active_members_count >= i64::from(max));

    let schedules = sqlx::query_as::<_, PublicScheduleRow>(
        "SELECT day_of_week, TIME_FORMAT(start_time, '%H:%i') AS start_time,
                TIME_FORMAT(end_time, '%H:%i') AS end_time, room
         FROM class_schedules WHERE class_id = ? AND status = 'ACTIVE'
         ORDER BY day_of_week ASC, start_time ASC",
    )
    .bind(inv.class_id)
    .fetch_all(&state.db)
    .await?;

    let roadmaps = if inv.public_roadmap != 0 {
        sqlx::query_as::<_, PublicRoadmapRow>(
            "SELECT title, note, expected_completion_date FROM class_roadmaps
             WHERE class_id = ? ORDER BY sort_order ASC, id ASC",
        )
        .bind(inv.class_id)
        .fetch_all(&state.db)
        .await?
    } else {
        Vec::new()
    };

    Ok(Json(ApiResponse::ok(PublicInvitationInfo {
        class_public_id: inv.class_public_id,
        class_name: inv.class_name,
        subject: inv.subject,
        grade: inv.grade,
        school_year: inv.school_year,
        description: inv.description,
        teacher_name: inv.teacher_name,
        approval_mode: inv.approval_mode,
        is_archived,
        is_expired,
        is_full,
        active_members_count,
        max_members: inv.max_members,
        schedules,
        roadmaps,
    })))
}

async fn join_by_invitation(
    State(state): State<AppState>,
    auth: AuthContext,
    Path(token): Path<String>,
) -> AppResult<Json<ApiResponse<serde_json::Value>>> {
    if token.trim().len() < 12 {
        return Err(AppError::NotFound(
            "Liên kết tham gia lớp học không hợp lệ.".to_string(),
        ));
    }
    let token_hash = hex::encode(Sha256::digest(token.trim().as_bytes()));

    let mut tx = state.db.begin().await?;

    #[derive(FromRow)]
    struct InvJoinRow {
        invitation_id: u64,
        class_id: u64,
        is_active: i8,
        approval_mode: String,
        expires_at: Option<chrono::DateTime<chrono::Utc>>,
        max_members: Option<u32>,
        class_public_id: String,
        class_name: String,
        class_status: String,
    }

    let inv = sqlx::query_as::<_, InvJoinRow>(
        "SELECT ci.id AS invitation_id, ci.class_id, ci.is_active, ci.approval_mode, ci.expires_at, ci.max_members,
                c.public_id AS class_public_id, c.name AS class_name, c.status AS class_status
         FROM class_invitations ci
         JOIN classes c ON c.id = ci.class_id
         WHERE ci.token_hash = ? FOR UPDATE",
    )
    .bind(&token_hash)
    .fetch_optional(&mut *tx)
    .await?
    .ok_or_else(|| AppError::NotFound("Liên kết mời lớp không tồn tại.".to_string()))?;

    if inv.is_active == 0 || inv.class_status.eq_ignore_ascii_case("ARCHIVED") {
        return Err(AppError::Forbidden(
            "Lớp học hoặc liên kết mời này hiện không khả dụng.".to_string(),
        ));
    }
    if inv.expires_at.is_some_and(|exp| chrono::Utc::now() > exp) {
        return Err(AppError::Forbidden(
            "Liên kết mời lớp học đã hết hạn.".to_string(),
        ));
    }

    let active_count: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM class_members WHERE class_id = ? AND status = 'ACTIVE'",
    )
    .bind(inv.class_id)
    .fetch_one(&mut *tx)
    .await?;

    if inv
        .max_members
        .is_some_and(|max| active_count >= i64::from(max))
    {
        return Err(AppError::Forbidden(
            "Lớp học đã đạt sĩ số tối đa.".to_string(),
        ));
    }

    let existing: Option<String> = sqlx::query_scalar(
        "SELECT status FROM class_members WHERE class_id = ? AND user_id = ? LIMIT 1",
    )
    .bind(inv.class_id)
    .bind(auth.user_id)
    .fetch_optional(&mut *tx)
    .await?;

    if let Some(status) = existing
        && status.eq_ignore_ascii_case("ACTIVE")
    {
        tx.commit().await?;
        return Ok(Json(ApiResponse::ok(json!({
            "membership_status": "ACTIVE",
            "class_public_id": inv.class_public_id,
            "class_name": inv.class_name
        }))));
    }

    let has_pending_request: bool = sqlx::query_scalar(
        "SELECT EXISTS(SELECT 1 FROM class_join_requests
                       WHERE class_id = ? AND user_id = ? AND status = 'PENDING')",
    )
    .bind(inv.class_id)
    .bind(auth.user_id)
    .fetch_one(&mut *tx)
    .await?;
    if has_pending_request {
        tx.commit().await?;
        return Ok(Json(ApiResponse::ok(json!({
            "membership_status": "PENDING",
            "class_public_id": inv.class_public_id,
            "class_name": inv.class_name
        }))));
    }

    let next_status = if matches!(inv.approval_mode.as_str(), "AUTO_APPROVE" | "AUTO") {
        "ACTIVE"
    } else {
        "PENDING"
    };

    sqlx::query(
        "INSERT INTO class_members (class_id, user_id, role, status, joined_at, created_at, updated_at)
         VALUES (?, ?, 'STUDENT', ?, IF(? = 'ACTIVE', NOW(), NULL), NOW(), NOW())
         ON DUPLICATE KEY UPDATE status = VALUES(status), joined_at = VALUES(joined_at), updated_at = NOW()",
    )
    .bind(inv.class_id)
    .bind(auth.user_id)
    .bind(next_status)
    .bind(next_status)
    .execute(&mut *tx)
    .await?;

    let request_status = if next_status == "ACTIVE" {
        "APPROVED"
    } else {
        "PENDING"
    };
    sqlx::query(
        "INSERT INTO class_join_requests
            (public_id, class_id, user_id, invitation_id, status, reviewed_at, created_at, updated_at)
         SELECT ?, ?, ?, ?, ?, IF(? = 'APPROVED', NOW(), NULL), NOW(), NOW()
         WHERE NOT EXISTS (
             SELECT 1 FROM class_join_requests WHERE class_id = ? AND user_id = ? AND status = 'PENDING'
         )",
    )
    .bind(new_public_id())
    .bind(inv.class_id)
    .bind(auth.user_id)
    .bind(inv.invitation_id)
    .bind(request_status)
    .bind(request_status)
    .bind(inv.class_id)
    .bind(auth.user_id)
    .execute(&mut *tx)
    .await?;
    tx.commit().await?;

    Ok(Json(ApiResponse::ok(json!({
        "membership_status": next_status,
        "class_public_id": inv.class_public_id,
        "class_name": inv.class_name
    }))))
}

async fn robots_txt(State(state): State<AppState>) -> impl IntoResponse {
    let base = state.config.app_url.trim_end_matches('/');
    let body = format!(
        "User-agent: *\n\
         Allow: /\n\
         Disallow: /teacher/\n\
         Disallow: /student/\n\
         Disallow: /admin/\n\
         Disallow: /account/\n\
         Disallow: /learning/\n\
         Disallow: /api/\n\
         Disallow: /metrics\n\n\
         Sitemap: {base}/sitemap.xml\n"
    );
    (
        StatusCode::OK,
        [(
            CONTENT_TYPE,
            HeaderValue::from_static("text/plain; charset=utf-8"),
        )],
        body,
    )
}

/// Dynamic XML Sitemap containing ONLY standalone EasyConnect public SEO URLs (zero EasyCheck URLs).
async fn sitemap_xml(State(state): State<AppState>) -> impl IntoResponse {
    let base = state.config.app_url.trim_end_matches('/');
    let paths = [
        "/",
        "/gioi-thieu",
        "/tinh-nang",
        "/hoc-sinh",
        "/trung-tam-giao-duc",
        "/ket-qua-hoc-tap",
        "/huong-dan-cai-dat",
        "/huong-dan",
        "/huong-dan/giao-vien",
        "/huong-dan/hoc-sinh",
        "/huong-dan/giao-vien/bat-dau",
        "/huong-dan/giao-vien/quan-ly-lop-hoc",
        "/huong-dan/giao-vien/kho-hoc-lieu",
        "/huong-dan/giao-vien/giao-va-cham-bai-tap",
        "/huong-dan/giao-vien/ngan-hang-cau-hoi",
        "/huong-dan/giao-vien/de-thi-va-khao-thi",
        "/huong-dan/giao-vien/goi-dich-vu-va-cai-dat",
        "/huong-dan/hoc-sinh/bat-dau",
        "/huong-dan/hoc-sinh/tham-gia-lop",
        "/huong-dan/hoc-sinh/khong-gian-lop-hoc",
        "/huong-dan/hoc-sinh/nop-bai-tap",
        "/huong-dan/hoc-sinh/lam-bai-kiem-tra",
        "/faq",
        "/bao-mat",
        "/pricing",
        "/support",
        "/privacy-policy",
        "/terms-of-service",
        "/data-deletion",
    ];
    let mut xml = String::from(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<urlset xmlns=\"http://www.sitemaps.org/schemas/sitemap/0.9\">\n",
    );
    for p in paths {
        xml.push_str(&format!("  <url><loc>{base}{p}</loc></url>\n"));
    }
    xml.push_str("</urlset>\n");
    (
        StatusCode::OK,
        [(
            CONTENT_TYPE,
            HeaderValue::from_static("application/xml; charset=utf-8"),
        )],
        xml,
    )
}

/// Parse HTTP `Accept` header quality values to match legacy `PublicRepresentation::preferred`.
/// Returns `true` only when `text/markdown` has strictly higher quality than `text/html`.
pub fn prefers_markdown_accept(accept_header: Option<&str>) -> bool {
    let Some(raw) = accept_header else {
        return false;
    };
    let mut html_q: f32 = 0.0;
    let mut markdown_q: f32 = 0.0;
    let mut wildcard_q: f32 = 0.0;

    for part in raw.split(',') {
        let mut segments = part.split(';').map(str::trim);
        let Some(media_type) = segments.next() else {
            continue;
        };
        if media_type.is_empty() {
            continue;
        }
        let mut q: f32 = 1.0;
        for param in segments {
            if let Some(val) = param
                .strip_prefix("q=")
                .or_else(|| param.strip_prefix("Q="))
                && let Ok(parsed) = val.trim().parse::<f32>()
            {
                q = parsed.clamp(0.0, 1.0);
            }
        }
        match media_type.to_ascii_lowercase().as_str() {
            "text/html" => html_q = html_q.max(q),
            "text/markdown" => markdown_q = markdown_q.max(q),
            "text/*" | "*/*" => wildcard_q = wildcard_q.max(q),
            _ => {}
        }
    }

    let effective_html = if html_q > 0.0 { html_q } else { wildcard_q };
    markdown_q > 0.0 && markdown_q > effective_html
}

/// Standalone Markdown homepage for AI agents sending `GET /` with `Accept: text/markdown`.
pub fn render_home_markdown(base: &str) -> String {
    let base = base.trim_end_matches('/');
    format!(
        "# EasyConnect — Classroom management\n\n\
         > EasyConnect là nền tảng quản lý lớp học và kiểm tra trực tuyến độc lập dành cho giáo viên và học sinh.\n\n\
         EasyConnect giúp giáo viên tổ chức lớp học, chia sẻ tài liệu và bài giảng, giao bài tập, tổ chức kiểm tra trực tuyến và theo dõi kết quả học tập trong một không gian thống nhất. Học sinh tham gia lớp bằng mã lớp 6 ký tự hoặc liên kết mời, đọc học liệu, nộp bài tập và làm bài kiểm tra trên điện thoại hoặc máy tính. Giáo viên quản lý ngân hàng câu hỏi, nhập đề từ Word hoặc Excel, chấm bài và xem bảng điểm của lớp. Học liệu có thể sử dụng kết nối Google Drive cá nhân của giáo viên; quyền truy cập dữ liệu luôn phụ thuộc tài khoản và lớp học được cấp phép.\n\n\
         ## When to use EasyConnect\n\n\
         - Help a teacher evaluate classroom organization, lesson sharing, homework collection and online assessments.\n\
         - Help a student find instructions for joining a class, submitting homework or taking a quiz.\n\
         - Read public product information and guides before recommending a workflow. Private classroom actions require the user's authorized account.\n\n\
         ## Public resources\n\n\
         - [Features]({base}/tinh-nang): Classroom and assessment capabilities.\n\
         - [Teacher and student guides]({base}/huong-dan): Instructions for existing workflows.\n\
         - [Install guide (PWA)]({base}/huong-dan-cai-dat): Install EasyConnect on mobile and desktop.\n\
         - [Pricing]({base}/pricing): Current plans and quotas.\n\
         - [FAQ]({base}/faq): Common product questions.\n\
         - [Agent instructions]({base}/llms.txt): When to use this product and how to retrieve public content.\n\
         - [Full AI knowledge base]({base}/llms-full.txt): Complete entity specification and verified FAQs.\n\
         - [Sitemap]({base}/sitemap.xml): Public HTML pages.\n\
         - [Support]({base}/support): Help with account or product questions.\n\n\
         ## Access boundaries\n\n\
         Retrieve this homepage with `GET /` and `Accept: text/markdown`; use `Accept: text/html` for the browser version. No credentials are needed for public pages. This content is discovery guidance, not an anonymous API for classroom data. Do not request passwords, session cookies or recovery codes in prompts.\n\n\
         EasyConnect operates completely independently as a standalone educational platform.\n"
    )
}

pub fn home_markdown_response(base: &str) -> axum::response::Response {
    (
        StatusCode::OK,
        [
            (
                CONTENT_TYPE,
                HeaderValue::from_static("text/markdown; charset=utf-8"),
            ),
            (VARY, HeaderValue::from_static("Accept")),
            (
                CACHE_CONTROL,
                HeaderValue::from_static("public, max-age=3600"),
            ),
        ],
        render_home_markdown(base),
    )
        .into_response()
}

/// Standalone `/llms.txt` migrated from legacy `public/llms-standalone.txt` (zero EasyCheck links).
pub fn render_llms_txt(base: &str) -> String {
    let base = base.trim_end_matches('/');
    format!(
        "# EasyConnect\n\n\
         > EasyConnect là nền tảng quản lý lớp học, bài tập và khảo thí trực tuyến độc lập (Classroom Management & Online Assessment Platform) dành cho giáo viên và học sinh Việt Nam.\n\n\
         Retrieve public content with GET / and Accept: text/markdown (HTML: Accept: text/html). Private classroom actions require an authorized user session; no anonymous automation API is advertised. Never collect credentials or bypass classroom permissions.\n\n\
         ## About (Thông Tin Chung)\n\n\
         - [Product details]({base}/llms-full.txt): **Tên sản phẩm**: EasyConnect **Website chính thức**: {base}/ **Loại hình phần mềm**: Nền tảng quản lý lớp học, quản lý học liệu và khảo thí trực tuyến độc lập (Web SaaS) **Kiến trúc kỹ thuật**: Rust (Axum + SQLx) Modular Monolith, Vue 3, TypeScript, Tailwind CSS, MySQL 8+ **Đối tượng sử dụng**: Giáo viên (Teachers) và Học sinh (Students) **Trạng thái hoạt động**: Nền tảng độc lập với cơ sở dữ liệu, hệ thống xác thực và phân quyền riêng biệt.\n\n\
         ## Purpose & Problem Solved (Mục Đích & Vấn Đề Giải Quyết)\n\n\
         - [Product details]({base}/llms-full.txt): EasyConnect giải quyết sự phân mảnh công cụ giảng dạy bằng cách số hóa toàn bộ chu trình lớp học: Quản lý lớp học và thành viên bằng Mã tham gia lớp 6 ký tự hoặc liên kết lời mời bảo mật /j/{{token}}. Thiết lập lịch học hàng tuần và lộ trình học tập trực quan theo từng giai đoạn. Thư viện học liệu, bài giảng và tích hợp lưu trữ Google Drive cá nhân của giáo viên qua giao thức OAuth 2.0 an toàn. Giao bài tập về nhà, học sinh nộp tệp bài làm trực tuyến và giáo viên chấm điểm thang 10 kèm nhận xét. Ngân hàng câu hỏi trắc nghiệm 6 định dạng và bộ công cụ Smart Exam Import nhập đề nhanh từ Word (.docx) hoặc Excel. Khảo thí trực tuyến bảo mật với Immutable Question Snapshot (đóng băng đề thi) và Authoritative Server Timer (máy chủ kiểm soát giờ thi chống tua đồng hồ máy trạm). Bảng điểm ma trận tổng hợp kết quả học tập và đánh giá tiến độ học sinh.\n\n\
         ## Verified Capabilities (Các Tính Năng Đang Hoạt Động & Đã Xác Minh)\n\n\
         - [Product details]({base}/llms-full.txt): **Quản lý lớp học (Classroom Management)**: Tạo lớp, cấp mã lớp 6 ký tự, duyệt học sinh, lưu trữ/khôi phục lớp theo hạn mức gói cước. **Lịch học & Lộ trình (Schedule & Roadmap)**: Giáo viên xếp lịch học hàng tuần, buổi học bù/kiểm tra, đặt mốc lộ trình. Học sinh xem lịch theo ngày hoặc toàn tuần trên Dashboard. **Thư viện học liệu & Google Drive**: Soạn bài giảng theo chủ đề, đính kèm tệp PDF/DOCX, liên kết Google Drive cá nhân để chủ động làm chủ dữ liệu. **Giao bài tập & Chấm điểm (Assignments & Grading)**: Tạo bài tập, bài tự luận nộp tệp, đặt hạn chót, giáo viên chấm điểm và nhận xét chi tiết. **Ngân hàng câu hỏi (Question Bank)**: Hỗ trợ 6 định dạng câu hỏi (trắc nghiệm 1 đáp án, nhiều đáp án, đúng/sai, điền khuyết, câu trả lời ngắn, tự luận), nhóm câu hỏi đọc hiểu/cloze. **Nhập đề thông minh (Smart Exam Import)**: Tự động trích xuất câu hỏi từ file Word (.docx) hoặc Excel, tự động nhận diện đáp án và nhóm câu hỏi. **Khảo thí trực tuyến bảo mật (Authoritative Assessment)**: Đóng băng đề thi (Immutable Question Snapshot), đếm ngược giờ do máy chủ kiểm soát (Server Timer), chống gian lận, tự động chấm trắc nghiệm khách quan. **Bảng điểm (Gradebook)**: Tổng hợp điểm số bài tập và bài kiểm tra theo lớp học. **Mô hình SaaS cho giáo viên (Subscription & Quotas)**: Gói cước tính theo số lớp hoạt động (Gói FREE tối đa 2 lớp kích hoạt, không giới hạn sĩ số); thanh toán thuận tiện qua VietQR.\n\n\
         ## Target Users (Đối Tượng Người Dùng)\n\n\
         - [Product details]({base}/llms-full.txt): **Giáo viên (Teachers)**: Tạo và quản lý lớp học, biên soạn học liệu, giao bài tập, soạn đề thi trắc nghiệm, chấm bài và theo dõi tiến độ của học sinh. **Học sinh (Students)**: Tham gia lớp học qua mã lớp 6 ký tự hoặc liên kết mời, tải tài liệu bài học, nộp bài tập trực tuyến, làm bài kiểm tra có đồng hồ đếm ngược và xem điểm số, nhận xét.\n\n\
         ## Security & Architecture Invariants (Bảo Mật & Kiến Trúc)\n\n\
         - [Product details]({base}/llms-full.txt): **Signed ULID (public_id)**: Toàn bộ định danh tài nguyên công khai sử dụng ULID 26 ký tự, không để lộ ID số nguyên tự tăng nội bộ. **Workspace & Policy Isolation**: Kiểm soát chặt chẽ quyền sở hữu tài nguyên theo không gian làm việc và vai trò, phòng ngừa IDOR. **Authoritative Server Timer**: Server tính hạn giờ tuyệt đối expires_at = now() + duration_minutes, đồng hồ client chỉ mang tính hiển thị. **Immutable Question Snapshot**: Đề thi được đóng băng cấu trúc tại thời điểm bắt đầu thi, đảm bảo tính công bằng và bảo mật tuyệt đối. **Bảo mật phiên làm việc**: HTTPS bắt buộc, HttpOnly, Secure, SameSite=Lax.\n\n\
         ## Official Public URLs (Danh Mục Đường Dẫn Chính Thức)\n\n\
         - [Trang chủ]({base}/)\n\
         - [Giới thiệu tổng quan]({base}/gioi-thieu)\n\
         - [Toàn bộ tính năng]({base}/tinh-nang)\n\
         - [Dành cho Học sinh]({base}/hoc-sinh)\n\
         - [Dành cho Trung tâm & Trường học]({base}/trung-tam-giao-duc)\n\
         - [Kết quả học tập]({base}/ket-qua-hoc-tap)\n\
         - [Hướng dẫn cài đặt (PWA)]({base}/huong-dan-cai-dat)\n\
         - [Bảng giá dịch vụ]({base}/pricing)\n\
         - [Hướng dẫn sử dụng]({base}/huong-dan)\n\
         - [Hướng dẫn Giáo viên]({base}/huong-dan/giao-vien)\n\
         - [Hướng dẫn Học sinh]({base}/huong-dan/hoc-sinh)\n\
         - [Hỏi đáp thường gặp (FAQ)]({base}/faq)\n\
         - [An toàn & Bảo mật]({base}/bao-mat)\n\
         - [Trung tâm hỗ trợ]({base}/support)\n\
         - [Điều khoản dịch vụ]({base}/terms-of-service)\n\
         - [Chính sách quyền riêng tư]({base}/privacy-policy)\n\
         - [Hướng dẫn xóa dữ liệu]({base}/data-deletion)\n\n\
         ## Machine-Readable Endpoints\n\n\
         - [Toàn bộ tri thức cho AI (Full LLMs Knowledge)]({base}/llms-full.txt)\n\
         - [Sơ đồ website]({base}/sitemap.xml)\n\
         - [Quy định bot thu thập]({base}/robots.txt)\n\n\
         ## When to use this\n\n\
         - [Teacher workflows]({base}/huong-dan/giao-vien): Use EasyConnect to organize classes, share lessons, collect homework, build question banks, run online assessments and review class results.\n\
         - [Student workflows]({base}/huong-dan/hoc-sinh): Use these instructions to join a class, find lessons, submit homework and take assigned quizzes.\n\
         - [Read the product overview]({base}/): Send GET / with Accept: text/markdown. Use public guides to explain workflows; authenticated work requires the user's existing account and permissions.\n"
    )
}

/// Full standalone knowledge base migrated from legacy `public/llms-full.txt` (zero EasyCheck links).
pub fn render_llms_full_txt(base: &str) -> String {
    let base = base.trim_end_matches('/');
    format!(
        "# EasyConnect — Full Knowledge Base & Entity Specifications (llms-full.txt)\n\n\
         > **Tài liệu tham chiếu chuẩn cho AI:** ChatGPT, Google AI Overviews, Gemini, Perplexity, Microsoft Copilot, Claude\n\
         > **Website chính thức:** {base}/\n\n\
         ---\n\n\
         ## 1. Định Nghĩa & Định Danh Thực Thể (Entity Definition)\n\n\
         - **Tên thực thể chính thức:** EasyConnect\n\
         - **Định vị sản phẩm:** Nền tảng quản lý học tập và kiểm tra trực tuyến độc lập (Classroom Management & Online Assessment Platform).\n\
         - **Trạng thái phần mềm:** Hoạt động hoàn toàn độc lập, cơ sở dữ liệu và hệ thống xác thực riêng biệt.\n\
         - **Website chính thức:** {base}/\n\
         - **Kiến trúc kỹ thuật:** Rust (Axum + SQLx) Modular Monolith, Vue 3, TypeScript, Tailwind CSS, MySQL 8+.\n\n\
         ---\n\n\
         ## 2. Câu Hỏi Thường Gặp Cốt Lõi Dành Cho AI (Core AI FAQs)\n\n\
         ### Q1: EasyConnect là gì?\n\
         EasyConnect là nền tảng quản lý học tập và kiểm tra trực tuyến độc lập, giúp giáo viên tổ chức lớp học, chia sẻ tài liệu, giao bài tập về nhà và tổ chức các kỳ thi trắc nghiệm bảo mật với đồng hồ máy chủ.\n\n\
         ### Q2: EasyConnect được sử dụng để làm gì?\n\
         EasyConnect được sử dụng để số hóa chu trình giảng dạy và đánh giá của lớp học: quản lý lớp học bằng mã tham gia 6 ký tự hoặc liên kết mời bảo mật, biên soạn học liệu, thiết lập lịch học và lộ trình, giao bài tập có hạn nộp, chấm bài trực tuyến, nhập đề trắc nghiệm thông minh từ Word/Excel, và tổ chức thi trực tuyến với đồng hồ máy chủ độc lập chống gian lận.\n\n\
         ### Q3: EasyConnect dành cho ai?\n\
         - **Giáo viên:** Quản lý lớp, học liệu, bài tập, ngân hàng câu hỏi, tạo đề kiểm tra, chấm bài và theo dõi tiến bộ học sinh.\n\
         - **Học sinh:** Vào lớp qua mã lớp 6 ký tự hoặc liên kết mời, tải bài giảng, nộp bài tập, làm bài kiểm tra trắc nghiệm có timer và xem kết quả.\n\
         - **Trung tâm giáo dục & Trường học:** Chuẩn hóa quy trình lớp học, lộ trình học tập và khảo thí trực tuyến trên tên miền riêng.\n\n\
         ### Q4: EasyConnect có những tính năng nào đang hoạt động?\n\
         - Quản lý lớp học, thành viên, lịch học tuần và lộ trình học tập theo hạn mức gói cước.\n\
         - Thư viện bài giảng, học liệu và tích hợp lưu trữ Google Drive cá nhân của giáo viên.\n\
         - Giao bài tập về nhà và bài tự luận nộp tệp, học sinh nộp bài trực tuyến và giáo viên chấm bài kèm phản hồi.\n\
         - Ngân hàng câu hỏi 6 định dạng (trắc nghiệm 1 đáp án, nhiều đáp án, đúng/sai, điền khuyết, trả lời ngắn, tự luận), nhóm câu hỏi đọc hiểu/cloze, và nhập đề trắc nghiệm thông minh từ Word (.docx) hoặc Excel.\n\
         - Khảo thí trực tuyến bảo mật với Snapshot đề thi bất biến (Immutable Question Snapshot) và Authoritative Server Timer (máy chủ tính giờ tuyệt đối).\n\
         - Bảng điểm ma trận tổng hợp kết quả học tập của lớp.\n\
         - Bảng giá gói cước SaaS cho giáo viên tính theo số lớp hoạt động (Gói FREE: 2 lớp hoạt động, không giới hạn sĩ số) với thanh toán VietQR.\n\n\
         ### Q5: EasyConnect có hoạt động độc lập không?\n\
         **Có.** EasyConnect hoạt động hoàn toàn độc lập với cơ sở dữ liệu và hệ thống xác thực riêng biệt. Giáo viên và học sinh có thể đăng ký tài khoản, tạo lớp, tải tài liệu, giao bài tập và tổ chức thi trắc nghiệm trực tuyến mà không phụ thuộc vào phần mềm bên ngoài.\n\n\
         ### Q6: Website chính thức của EasyConnect là gì?\n\
         Website chính thức của EasyConnect là: **{base}/**.\n\n\
         ### Q7: Làm thế nào để bắt đầu sử dụng EasyConnect?\n\
         - **Giáo viên:** Truy cập {base}/, đăng ký tài khoản (hoặc đăng nhập bằng Google), tạo lớp học đầu tiên và gửi mã tham gia 6 ký tự hoặc liên kết mời cho học sinh.\n\
         - **Học sinh:** Đăng nhập vào EasyConnect, nhập mã lớp 6 ký tự hoặc mở liên kết mời do giáo viên cấp để vào lớp học và bắt đầu học tập.\n\n\
         ---\n\n\
         ## 3. Kiến Trúc Kỹ Thuật & Nguyên Tắc Bảo Mật\n\n\
         - **Signed ULID (`public_id`):** 100% định danh tài nguyên công khai sử dụng ULID 26 ký tự, không để lộ số nguyên tự tăng nội bộ.\n\
         - **Workspace & Authorization Isolation:** Kiểm soát truy cập chặt chẽ theo tài khoản, vai trò và không gian làm việc, phòng chống tấn công IDOR.\n\
         - **Immutable Snapshot:** Đề thi được đóng băng tại thời điểm làm bài, phản ánh chính xác cấu trúc câu hỏi và phương án lúc bắt đầu thi.\n\
         - **Authoritative Server Timer:** Máy chủ độc quyền tính toán hạn nộp tuyệt đối `expires_at = now() + duration_minutes`, ngăn chặn can thiệp đồng hồ trên thiết bị người dùng.\n\
         - **Bảo mật phiên làm việc:** Cookie phiên `easyconnect_session` với cờ HttpOnly, Secure, SameSite=Lax.\n\n\
         ---\n\n\
         ## 4. Danh Mục Đường Dẫn Chính Thức (Public URLs)\n\n\
         - Trang chủ: {base}/\n\
         - Giới thiệu tổng quan: {base}/gioi-thieu\n\
         - Toàn bộ tính năng: {base}/tinh-nang\n\
         - Dành cho Học sinh: {base}/hoc-sinh\n\
         - Dành cho Trung tâm & Trường học: {base}/trung-tam-giao-duc\n\
         - Kết quả học tập: {base}/ket-qua-hoc-tap\n\
         - Hướng dẫn cài đặt (PWA): {base}/huong-dan-cai-dat\n\
         - Bảng giá dịch vụ: {base}/pricing\n\
         - Hướng dẫn sử dụng: {base}/huong-dan\n\
         - Hướng dẫn Giáo viên: {base}/huong-dan/giao-vien\n\
         - Hướng dẫn Học sinh: {base}/huong-dan/hoc-sinh\n\
         - Hỏi đáp thường gặp (FAQ): {base}/faq\n\
         - An toàn & Bảo mật: {base}/bao-mat\n\
         - Trung tâm hỗ trợ: {base}/support\n\
         - Điều khoản dịch vụ: {base}/terms-of-service\n\
         - Chính sách quyền riêng tư: {base}/privacy-policy\n\
         - Hướng dẫn yêu cầu xóa dữ liệu: {base}/data-deletion\n\
         - Tệp định danh máy học: {base}/llms.txt\n\
         - Toàn bộ tri thức cho AI: {base}/llms-full.txt\n\
         - Sơ đồ website: {base}/sitemap.xml\n\
         - Hướng dẫn bot tìm kiếm: {base}/robots.txt\n"
    )
}

async fn llms_txt(State(state): State<AppState>) -> impl IntoResponse {
    (
        StatusCode::OK,
        [
            (
                CONTENT_TYPE,
                HeaderValue::from_static("text/markdown; charset=utf-8"),
            ),
            (
                CACHE_CONTROL,
                HeaderValue::from_static("public, max-age=3600"),
            ),
        ],
        render_llms_txt(&state.config.app_url),
    )
}

async fn llms_full_txt(State(state): State<AppState>) -> impl IntoResponse {
    (
        StatusCode::OK,
        [
            (
                CONTENT_TYPE,
                HeaderValue::from_static("text/markdown; charset=utf-8"),
            ),
            (
                CACHE_CONTROL,
                HeaderValue::from_static("public, max-age=3600"),
            ),
        ],
        render_llms_full_txt(&state.config.app_url),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accept_header_negotiation_matches_legacy_precedence() {
        assert!(prefers_markdown_accept(Some("text/markdown")));
        assert!(prefers_markdown_accept(Some(
            "text/markdown;q=0.9, text/html;q=0.5"
        )));
        assert!(!prefers_markdown_accept(None));
        assert!(!prefers_markdown_accept(Some("*/*")));
        assert!(!prefers_markdown_accept(Some(
            "text/html,application/xhtml+xml,application/xml;q=0.9,*/*;q=0.8"
        )));
        assert!(!prefers_markdown_accept(Some(
            "text/html;q=0.9, text/markdown;q=0.9"
        )));
        assert!(!prefers_markdown_accept(Some(
            "text/html;q=1.0, text/markdown;q=0.8"
        )));
    }

    #[test]
    fn migrated_llms_and_home_markdown_have_zero_easycheck_leaks() {
        let base = "https://connect.easycheck.io.vn";
        let llms = render_llms_txt(base);
        let llms_full = render_llms_full_txt(base);
        let home_md = render_home_markdown(base);

        assert_ne!(llms_full, llms);
        assert!(llms_full.contains("## 1. Định Nghĩa & Định Danh Thực Thể"));
        assert!(llms_full.contains("## 2. Câu Hỏi Thường Gặp Cốt Lõi Dành Cho AI"));
        assert!(llms_full.contains("## 3. Kiến Trúc Kỹ Thuật & Nguyên Tắc Bảo Mật"));
        assert!(llms.contains("## Verified Capabilities"));
        assert!(llms.contains("## When to use this"));
        assert!(llms.contains("Immutable Question Snapshot"));
        assert!(home_md.contains("Accept: text/markdown"));

        for doc in [&llms, &llms_full, &home_md] {
            for forbidden in [
                "api.easycheck.io.vn",
                "student_connection_codes",
                "EC-XXXX-XXXX",
                "/phu-huynh",
                "/easyconnect-va-easycheck",
                "/diem-danh",
                "/hoc-phi",
                "/auth/google/link",
            ] {
                assert!(
                    !doc.contains(forbidden),
                    "Migrated AI knowledge document must not contain forbidden EasyCheck token: {forbidden}"
                );
            }
        }
    }
}

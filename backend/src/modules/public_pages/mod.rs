use crate::app::AppState;
use crate::error::{AppError, AppResult};
use crate::modules::auth::AuthContext;
use crate::shared::{ApiResponse, new_public_id};
use axum::Json;
use axum::Router;
use axum::extract::{Path, State};
use axum::http::header::{CONTENT_TYPE, LOCATION};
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

async fn llms_txt(State(state): State<AppState>) -> impl IntoResponse {
    let base = state.config.app_url.trim_end_matches('/');
    let body = format!(
        "# EasyConnect\n\n\
         > EasyConnect ({base}) is an independent educational platform for classroom management, learning materials, homework/essay assessments, question banks, online examinations with server-authoritative timers, and personal Google Drive integration.\n\n\
         ## Public Documentation\n\
         - Homepage: {base}/\n\
         - About: {base}/gioi-thieu\n\
         - Features: {base}/tinh-nang\n\
         - Students: {base}/hoc-sinh\n\
         - Education Centers: {base}/trung-tam-giao-duc\n\
         - Learning Results: {base}/ket-qua-hoc-tap\n\
         - Guides: {base}/huong-dan\n\
         - Install Guide (PWA): {base}/huong-dan-cai-dat\n\
         - FAQ: {base}/faq\n\
         - Security: {base}/bao-mat\n\
         - Pricing: {base}/pricing\n\
         - Support: {base}/support\n\
         - Privacy Policy: {base}/privacy-policy\n\
         - Terms of Service: {base}/terms-of-service\n\
         - Data Deletion: {base}/data-deletion\n"
    );
    (
        StatusCode::OK,
        [(
            CONTENT_TYPE,
            HeaderValue::from_static("text/markdown; charset=utf-8"),
        )],
        body,
    )
}

async fn llms_full_txt(State(state): State<AppState>) -> impl IntoResponse {
    llms_txt(State(state)).await
}

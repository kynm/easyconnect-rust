use super::{active_class_count, active_class_limit};
use crate::app::AppState;
use crate::error::{AppError, AppResult};
use crate::modules::auth::AuthContext;
use crate::modules::examinations::extra::load_student_attempt_results;
use crate::security::audit::record_audit;
use crate::shared::{ApiResponse, is_valid_public_id, new_public_id};
use axum::extract::{Path, State};
use axum::routing::{get, patch, post};
use axum::{Json, Router};
use chrono::{Duration, NaiveDate, Utc};
use rand::RngCore;
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use sqlx::FromRow;

pub fn extra_router() -> Router<AppState> {
    Router::new()
        .route("/api/v1/classes/{public_id}", patch(update_class))
        .route("/api/v1/classes/{public_id}/archive", post(archive_class))
        .route(
            "/api/v1/classes/{public_id}/unarchive",
            post(unarchive_class),
        )
        .route("/api/v1/classes/{public_id}/invite", get(get_invitation))
        .route(
            "/api/v1/classes/{public_id}/invite/regenerate",
            post(regenerate_invitation),
        )
        .route(
            "/api/v1/classes/{public_id}/join-requests",
            get(list_join_requests),
        )
        .route(
            "/api/v1/classes/{public_id}/join-requests/{req_pub}/approve",
            post(approve_join_request),
        )
        .route(
            "/api/v1/classes/{public_id}/join-requests/{req_pub}/reject",
            post(reject_join_request),
        )
        .route(
            "/api/v1/classes/{public_id}/students/{student_public_id}/remove",
            post(remove_student),
        )
        .route(
            "/api/v1/classes/{public_id}/comments",
            get(list_student_comments).post(create_student_comment),
        )
        .route(
            "/api/v1/classes/{public_id}/learning-summary",
            get(class_learning_summary),
        )
        .route("/api/v1/dashboard", get(unified_dashboard))
        .route("/api/v1/learning/results", get(learning_results_overview))
        .route(
            "/api/v1/learning/results/{class_public_id}",
            get(learning_results_by_class),
        )
}

async fn remove_student(
    State(state): State<AppState>,
    auth: AuthContext,
    Path((public_id, student_public_id)): Path<(String, String)>,
) -> AppResult<Json<ApiResponse<Value>>> {
    auth.require_role("teacher")?;
    if !is_valid_public_id(&public_id) || !is_valid_public_id(&student_public_id) {
        return Err(AppError::NotFound(
            "Không tìm thấy lớp hoặc học sinh.".into(),
        ));
    }
    let mut tx = state.db.begin().await?;
    let class_id: u64 = sqlx::query_scalar(
        "SELECT c.id FROM classes c
         WHERE c.public_id = ? AND (c.workspace_id = ? OR c.workspace_id IS NULL)
           AND (c.owner_teacher_id = ? OR EXISTS(
               SELECT 1 FROM class_members m WHERE m.class_id = c.id AND m.user_id = ?
                AND m.status = 'ACTIVE' AND m.role IN ('TEACHER','ASSISTANT')
           )) FOR UPDATE",
    )
    .bind(&public_id)
    .bind(auth.active_workspace_id)
    .bind(auth.user_id)
    .bind(auth.user_id)
    .fetch_optional(&mut *tx)
    .await?
    .ok_or_else(|| AppError::Forbidden("Bạn không có quyền quản lý học sinh của lớp.".into()))?;
    let changed = sqlx::query(
        "UPDATE class_members m JOIN users u ON u.id = m.user_id
         SET m.status = 'REMOVED', m.updated_at = NOW()
         WHERE m.class_id = ? AND u.public_id = ? AND m.role = 'STUDENT' AND m.status = 'ACTIVE'",
    )
    .bind(class_id)
    .bind(&student_public_id)
    .execute(&mut *tx)
    .await?
    .rows_affected();
    if changed == 0 {
        return Err(AppError::NotFound(
            "Học sinh hiện không là thành viên đang học của lớp.".into(),
        ));
    }
    tx.commit().await?;
    record_audit(
        &state.db,
        Some(auth.user_id),
        "CLASS_MEMBER_REMOVE",
        Some("Classroom"),
        Some(class_id),
        json!({"student_public_id": student_public_id}),
        None,
        None,
    )
    .await;
    Ok(Json(ApiResponse::ok(json!({"removed": true}))))
}

async fn ensure_teacher_owns_or_staff(
    db: &sqlx::MySqlPool,
    user_id: u64,
    public_id: &str,
) -> AppResult<u64> {
    if !is_valid_public_id(public_id) {
        return Err(AppError::NotFound("Không tìm thấy lớp học.".to_string()));
    }
    sqlx::query_scalar::<_, u64>(
        "SELECT c.id FROM classes c
         LEFT JOIN class_members cm ON cm.class_id = c.id AND cm.user_id = ? AND cm.status = 'ACTIVE' AND cm.role IN ('OWNER','TEACHER','ASSISTANT')
         WHERE c.public_id = ? AND (c.owner_teacher_id = ? OR cm.id IS NOT NULL) LIMIT 1",
    )
    .bind(user_id)
    .bind(public_id)
    .bind(user_id)
    .fetch_optional(db)
    .await?
    .ok_or_else(|| AppError::Forbidden("Bạn không có quyền quản lý lớp học này.".to_string()))
}

#[derive(Debug, Deserialize)]
pub struct UpdateClassRequest {
    pub name: Option<String>,
    pub subject: Option<String>,
    pub grade: Option<String>,
    pub school_year: Option<String>,
    pub description: Option<String>,
    pub join_policy: Option<String>,
    pub allow_student_posts: Option<bool>,
    pub public_roadmap: Option<bool>,
}

pub async fn update_class(
    State(state): State<AppState>,
    auth: AuthContext,
    Path(public_id): Path<String>,
    Json(payload): Json<UpdateClassRequest>,
) -> AppResult<Json<ApiResponse<Value>>> {
    auth.require_role("teacher")?;
    let class_id = ensure_teacher_owns_or_staff(&state.db, auth.user_id, &public_id).await?;

    if let Some(ref n) = payload.name
        && (n.trim().len() < 2 || n.trim().len() > 150)
    {
        return Err(AppError::Validation(
            "Tên lớp phải từ 2 đến 150 ký tự.".to_string(),
        ));
    }

    sqlx::query(
        "UPDATE classes
         SET name = COALESCE(?, name),
             subject = COALESCE(?, subject),
             grade = COALESCE(?, grade),
             school_year = COALESCE(?, school_year),
             description = COALESCE(?, description),
             join_policy = COALESCE(?, join_policy),
             allow_student_posts = COALESCE(?, allow_student_posts),
             public_roadmap = COALESCE(?, public_roadmap),
             updated_at = NOW()
         WHERE id = ?",
    )
    .bind(payload.name.as_deref().map(str::trim))
    .bind(payload.subject.as_deref().map(str::trim))
    .bind(payload.grade.as_deref().map(str::trim))
    .bind(payload.school_year.as_deref().map(str::trim))
    .bind(payload.description.as_deref())
    .bind(
        payload
            .join_policy
            .as_deref()
            .map(|s| s.trim().to_ascii_uppercase()),
    )
    .bind(payload.allow_student_posts.map(i8::from))
    .bind(payload.public_roadmap.map(i8::from))
    .bind(class_id)
    .execute(&state.db)
    .await?;

    Ok(Json(ApiResponse::ok(
        json!({ "updated": true, "public_id": public_id }),
    )))
}

pub async fn archive_class(
    State(state): State<AppState>,
    auth: AuthContext,
    Path(public_id): Path<String>,
) -> AppResult<Json<ApiResponse<Value>>> {
    set_class_active(&state, &auth, &public_id, false).await
}

pub async fn unarchive_class(
    State(state): State<AppState>,
    auth: AuthContext,
    Path(public_id): Path<String>,
) -> AppResult<Json<ApiResponse<Value>>> {
    set_class_active(&state, &auth, &public_id, true).await
}

async fn set_class_active(
    state: &AppState,
    auth: &AuthContext,
    public_id: &str,
    activate: bool,
) -> AppResult<Json<ApiResponse<Value>>> {
    auth.require_role("teacher")?;
    if !is_valid_public_id(public_id) {
        return Err(AppError::NotFound("Không tìm thấy lớp học.".to_string()));
    }

    let mut tx = state.db.begin().await?;
    let _: u64 = sqlx::query_scalar("SELECT id FROM users WHERE id = ? FOR UPDATE")
        .bind(auth.user_id)
        .fetch_one(&mut *tx)
        .await?;
    let (class_id, current_status): (u64, String) = sqlx::query_as(
        "SELECT id, status FROM classes WHERE public_id = ? AND owner_teacher_id = ?
           AND (workspace_id = ? OR workspace_id IS NULL) FOR UPDATE",
    )
    .bind(public_id)
    .bind(auth.user_id)
    .bind(auth.active_workspace_id)
    .fetch_optional(&mut *tx)
    .await?
    .ok_or_else(|| AppError::Forbidden("Bạn không có quyền quản lý lớp học này.".to_string()))?;

    let status = if activate { "ACTIVE" } else { "ARCHIVED" };
    if current_status == status {
        return Ok(Json(ApiResponse::ok(json!({ "status": status }))));
    }

    if activate
        && let Some(max_limit) = active_class_limit(&mut tx, auth.user_id).await?
        && active_class_count(&mut tx, auth.user_id).await? >= max_limit
    {
        return Err(AppError::Forbidden(format!(
            "Đã đạt giới hạn {max_limit} lớp đang hoạt động theo gói hiện tại (EC-CLASS-002)."
        )));
    }

    sqlx::query("UPDATE classes SET status = ?, updated_at = NOW() WHERE id = ?")
        .bind(status)
        .bind(class_id)
        .execute(&mut *tx)
        .await?;
    let active_count = active_class_count(&mut tx, auth.user_id).await?;
    sqlx::query(
        "INSERT INTO teacher_usages (user_id, active_classes_count, total_classes_count, storage_used_bytes, created_at, updated_at)
         SELECT ?, ?, COUNT(*), 0, NOW(), NOW() FROM classes WHERE owner_teacher_id = ?
         ON DUPLICATE KEY UPDATE active_classes_count = ?, updated_at = NOW()",
    )
    .bind(auth.user_id)
    .bind(active_count)
    .bind(auth.user_id)
    .bind(active_count)
    .execute(&mut *tx)
    .await?;
    tx.commit().await?;

    record_audit(
        &state.db,
        Some(auth.user_id),
        if activate {
            "CLASS_UNARCHIVE"
        } else {
            "CLASS_ARCHIVE"
        },
        Some("Classroom"),
        Some(class_id),
        json!({ "public_id": public_id }),
        None,
        None,
    )
    .await;
    Ok(Json(ApiResponse::ok(json!({ "status": status }))))
}

#[derive(Debug, Serialize, FromRow)]
pub struct InvitationDto {
    pub public_id: String,
    pub token: Option<String>,
    pub approval_mode: String,
    pub is_active: i8,
    pub max_members: Option<u32>,
    pub expires_at: Option<chrono::DateTime<chrono::Utc>>,
}

pub async fn get_invitation(
    State(state): State<AppState>,
    auth: AuthContext,
    Path(public_id): Path<String>,
) -> AppResult<Json<ApiResponse<Value>>> {
    auth.require_role("teacher")?;
    let class_id = ensure_teacher_owns_or_staff(&state.db, auth.user_id, &public_id).await?;

    let inv = sqlx::query_as::<_, InvitationDto>(
        "SELECT public_id, token, approval_mode, is_active, max_members, expires_at
         FROM class_invitations WHERE class_id = ? AND is_active = 1
         ORDER BY id DESC LIMIT 1",
    )
    .bind(class_id)
    .fetch_optional(&state.db)
    .await?;

    Ok(Json(ApiResponse::ok(json!({ "invitation": inv }))))
}

#[derive(Debug, Deserialize)]
pub struct RegenerateInviteRequest {
    pub approval_mode: Option<String>,
    pub max_members: Option<u32>,
    pub expires_days: Option<i64>,
}

pub async fn regenerate_invitation(
    State(state): State<AppState>,
    auth: AuthContext,
    Path(public_id): Path<String>,
    Json(payload): Json<RegenerateInviteRequest>,
) -> AppResult<Json<ApiResponse<InvitationDto>>> {
    auth.require_role("teacher")?;
    let class_id = ensure_teacher_owns_or_staff(&state.db, auth.user_id, &public_id).await?;

    let mut raw_bytes = [0u8; 16];
    rand::rngs::OsRng.fill_bytes(&mut raw_bytes);
    let plain_token = hex::encode(raw_bytes);
    let token_hash = hex::encode(Sha256::digest(plain_token.as_bytes()));
    let inv_pub = new_public_id();

    let requested_mode = payload
        .approval_mode
        .as_deref()
        .unwrap_or("MANUAL")
        .trim()
        .to_ascii_uppercase();
    let approval_mode = match requested_mode.as_str() {
        "MANUAL" | "REQUIRE_APPROVAL" => "REQUIRE_APPROVAL".to_owned(),
        "AUTO" | "AUTO_APPROVE" => "AUTO_APPROVE".to_owned(),
        _ => {
            return Err(AppError::Validation(
                "Chế độ duyệt liên kết mời không hợp lệ.".into(),
            ));
        }
    };
    let expires_at = payload
        .expires_days
        .filter(|&d| d > 0 && d <= 365)
        .map(|d| Utc::now() + Duration::days(d));

    let mut tx = state.db.begin().await?;
    sqlx::query(
        "UPDATE class_invitations SET is_active = 0, updated_at = NOW() WHERE class_id = ?",
    )
    .bind(class_id)
    .execute(&mut *tx)
    .await?;

    sqlx::query(
        "INSERT INTO class_invitations (public_id, class_id, token_hash, token, is_active, approval_mode, expires_at, max_members, created_at, updated_at)
         VALUES (?, ?, ?, ?, 1, ?, ?, ?, NOW(), NOW())",
    )
    .bind(&inv_pub)
    .bind(class_id)
    .bind(&token_hash)
    .bind(&plain_token)
    .bind(&approval_mode)
    .bind(expires_at)
    .bind(payload.max_members)
    .execute(&mut *tx)
    .await?;
    tx.commit().await?;

    Ok(Json(ApiResponse::ok(InvitationDto {
        public_id: inv_pub,
        token: Some(plain_token),
        approval_mode,
        is_active: 1,
        max_members: payload.max_members,
        expires_at,
    })))
}

#[derive(Debug, Serialize, FromRow)]
pub struct JoinRequestDto {
    pub public_id: String,
    pub user_public_id: String,
    pub user_name: String,
    pub user_email: Option<String>,
    pub status: String,
    pub created_at: Option<chrono::DateTime<chrono::Utc>>,
}

pub async fn list_join_requests(
    State(state): State<AppState>,
    auth: AuthContext,
    Path(public_id): Path<String>,
) -> AppResult<Json<ApiResponse<Vec<JoinRequestDto>>>> {
    auth.require_role("teacher")?;
    let class_id = ensure_teacher_owns_or_staff(&state.db, auth.user_id, &public_id).await?;

    let rows = sqlx::query_as::<_, JoinRequestDto>(
        "SELECT public_id, user_public_id, user_name, user_email, status, created_at FROM (
             SELECT cjr.public_id, u.public_id AS user_public_id, u.name AS user_name,
                    u.email AS user_email, cjr.status, cjr.created_at
             FROM class_join_requests cjr JOIN users u ON u.id = cjr.user_id WHERE cjr.class_id = ?
             UNION ALL
             SELECT u.public_id, u.public_id, u.name, u.email, cm.status, cm.created_at
             FROM class_members cm JOIN users u ON u.id = cm.user_id
             WHERE cm.class_id = ? AND cm.role = 'STUDENT' AND cm.status = 'PENDING'
               AND NOT EXISTS (SELECT 1 FROM class_join_requests r
                               WHERE r.class_id = cm.class_id AND r.user_id = cm.user_id AND r.status = 'PENDING')
         ) requests
         ORDER BY FIELD(status, 'PENDING', 'APPROVED', 'REJECTED'), created_at DESC",
    )
    .bind(class_id)
    .bind(class_id)
    .fetch_all(&state.db)
    .await?;

    Ok(Json(ApiResponse::ok(rows)))
}

pub async fn approve_join_request(
    State(state): State<AppState>,
    auth: AuthContext,
    Path((class_pub, req_pub)): Path<(String, String)>,
) -> AppResult<Json<ApiResponse<Value>>> {
    review_join_request(&state, &auth, &class_pub, &req_pub, true).await?;
    Ok(Json(ApiResponse::ok(json!({ "approved": true }))))
}

pub async fn reject_join_request(
    State(state): State<AppState>,
    auth: AuthContext,
    Path((class_pub, req_pub)): Path<(String, String)>,
) -> AppResult<Json<ApiResponse<Value>>> {
    review_join_request(&state, &auth, &class_pub, &req_pub, false).await?;
    Ok(Json(ApiResponse::ok(json!({ "rejected": true }))))
}

async fn review_join_request(
    state: &AppState,
    auth: &AuthContext,
    class_pub: &str,
    req_pub: &str,
    approve: bool,
) -> AppResult<()> {
    auth.require_role("teacher")?;
    let class_id = ensure_teacher_owns_or_staff(&state.db, auth.user_id, class_pub).await?;
    if !is_valid_public_id(req_pub) {
        return Err(AppError::NotFound(
            "Không tìm thấy yêu cầu tham gia.".into(),
        ));
    }

    let mut tx = state.db.begin().await?;
    sqlx::query_scalar::<_, u64>("SELECT id FROM classes WHERE id = ? FOR UPDATE")
        .bind(class_id)
        .fetch_one(&mut *tx)
        .await?;

    #[derive(FromRow)]
    struct RequestRow {
        id: u64,
        user_id: u64,
        status: String,
        invitation_id: Option<u64>,
    }

    let request = sqlx::query_as::<_, RequestRow>(
        "SELECT id, user_id, status, invitation_id
         FROM class_join_requests WHERE public_id = ? AND class_id = ? FOR UPDATE",
    )
    .bind(req_pub)
    .bind(class_id)
    .fetch_optional(&mut *tx)
    .await?;

    let student_id = if let Some(request) = request.as_ref() {
        if request.status != "PENDING" {
            return Err(AppError::Conflict("Yêu cầu đã được xử lý trước đó.".into()));
        }
        if approve && let Some(invitation_id) = request.invitation_id {
            let limit: Option<u32> = sqlx::query_scalar(
                "SELECT max_members FROM class_invitations WHERE id = ? AND class_id = ?",
            )
            .bind(invitation_id)
            .bind(class_id)
            .fetch_optional(&mut *tx)
            .await?
            .flatten();
            if let Some(limit) = limit {
                let active: i64 = sqlx::query_scalar(
                    "SELECT COUNT(*) FROM class_members WHERE class_id = ? AND status = 'ACTIVE'",
                )
                .bind(class_id)
                .fetch_one(&mut *tx)
                .await?;
                if active >= i64::from(limit) {
                    return Err(AppError::Conflict("Lớp học đã đạt sĩ số tối đa.".into()));
                }
            }
        }
        request.user_id
    } else {
        // Code joins in Laravel and Rust were stored as pending member rows.
        sqlx::query_scalar(
            "SELECT cm.user_id FROM class_members cm JOIN users u ON u.id = cm.user_id
             WHERE cm.class_id = ? AND u.public_id = ? AND cm.role = 'STUDENT' AND cm.status = 'PENDING'
               AND NOT EXISTS (SELECT 1 FROM class_join_requests r
                               WHERE r.class_id = cm.class_id AND r.user_id = cm.user_id AND r.status = 'PENDING')
             FOR UPDATE OF cm",
        )
        .bind(class_id)
        .bind(req_pub)
        .fetch_optional(&mut *tx)
        .await?
        .ok_or_else(|| AppError::NotFound("Không tìm thấy yêu cầu đang chờ duyệt.".into()))?
    };

    if let Some(request) = request {
        sqlx::query(
            "UPDATE class_join_requests SET status = ?, reviewed_by = ?, reviewed_at = NOW(),
                    updated_at = NOW() WHERE id = ?",
        )
        .bind(if approve { "APPROVED" } else { "REJECTED" })
        .bind(auth.user_id)
        .bind(request.id)
        .execute(&mut *tx)
        .await?;
    }

    if approve {
        sqlx::query(
            "INSERT INTO class_members (class_id, user_id, role, status, joined_at, created_at, updated_at)
             VALUES (?, ?, 'STUDENT', 'ACTIVE', NOW(), NOW(), NOW())
             ON DUPLICATE KEY UPDATE joined_at = IF(role = 'STUDENT', COALESCE(joined_at, NOW()), joined_at),
                 status = IF(role = 'STUDENT', 'ACTIVE', status), updated_at = NOW()",
        )
        .bind(class_id)
        .bind(student_id)
        .execute(&mut *tx)
        .await?;
    } else {
        sqlx::query(
            "UPDATE class_members SET status = 'REJECTED', updated_at = NOW()
             WHERE class_id = ? AND user_id = ? AND role = 'STUDENT' AND status = 'PENDING'",
        )
        .bind(class_id)
        .bind(student_id)
        .execute(&mut *tx)
        .await?;
    }

    tx.commit().await?;
    record_audit(
        &state.db,
        Some(auth.user_id),
        if approve {
            "CLASS_JOIN_REQUEST_APPROVED"
        } else {
            "CLASS_JOIN_REQUEST_REJECTED"
        },
        Some("Classroom"),
        Some(class_id),
        json!({ "request_public_id": req_pub }),
        None,
        None,
    )
    .await;
    Ok(())
}

#[derive(Debug, Serialize, FromRow)]
pub struct StudentCommentDto {
    pub public_id: String,
    pub student_public_id: String,
    pub student_name: String,
    pub teacher_name: String,
    pub period_type: String,
    pub period_key: String,
    pub title: Option<String>,
    pub comment_date: Option<NaiveDate>,
    pub comment: Option<String>,
    pub created_at: Option<chrono::DateTime<chrono::Utc>>,
}

pub async fn list_student_comments(
    State(state): State<AppState>,
    auth: AuthContext,
    Path(class_pub): Path<String>,
) -> AppResult<Json<ApiResponse<Vec<StudentCommentDto>>>> {
    if !is_valid_public_id(&class_pub) {
        return Err(AppError::NotFound("Không tìm thấy lớp học.".to_string()));
    }

    let rows = if auth.require_role("teacher").is_ok() {
        let cid = comment_staff_class(&state, &auth, &class_pub).await?;
        sqlx::query_as::<_, StudentCommentDto>(
            "SELECT sc.public_id, s.public_id AS student_public_id, s.name AS student_name, t.name AS teacher_name,
                    sc.period_type, sc.period_key, sc.title, sc.comment_date, sc.comment, sc.created_at
             FROM student_comments sc
             JOIN users s ON s.id = sc.student_id
             JOIN users t ON t.id = sc.teacher_id
             WHERE sc.class_id = ?
             ORDER BY sc.comment_date DESC, sc.created_at DESC LIMIT 200",
        )
        .bind(cid)
        .fetch_all(&state.db)
        .await?
    } else {
        auth.require_role("student")?;
        let cid: u64 = sqlx::query_scalar(
            "SELECT c.id FROM classes c
             JOIN class_members cm ON cm.class_id = c.id AND cm.user_id = ? AND cm.status = 'ACTIVE' AND cm.role = 'STUDENT'
             WHERE c.public_id = ? LIMIT 1",
        )
        .bind(auth.user_id)
        .bind(&class_pub)
        .fetch_optional(&state.db)
        .await?
        .ok_or_else(|| AppError::Forbidden("Bạn không thuộc lớp học này.".to_string()))?;

        sqlx::query_as::<_, StudentCommentDto>(
            "SELECT sc.public_id, s.public_id AS student_public_id, s.name AS student_name, t.name AS teacher_name,
                    sc.period_type, sc.period_key, sc.title, sc.comment_date, sc.comment, sc.created_at
             FROM student_comments sc
             JOIN users s ON s.id = sc.student_id
             JOIN users t ON t.id = sc.teacher_id
             WHERE sc.class_id = ? AND sc.student_id = ?
             ORDER BY sc.comment_date DESC, sc.id DESC LIMIT 100",
        )
        .bind(cid)
        .bind(auth.user_id)
        .fetch_all(&state.db)
        .await?
    };

    Ok(Json(ApiResponse::ok(rows)))
}

async fn comment_staff_class(
    state: &AppState,
    auth: &AuthContext,
    public_id: &str,
) -> AppResult<u64> {
    auth.require_role("teacher")?;
    if !is_valid_public_id(public_id) {
        return Err(AppError::NotFound("Không tìm thấy lớp học.".into()));
    }
    sqlx::query_scalar(
        "SELECT c.id FROM classes c LEFT JOIN class_members m ON m.class_id = c.id
         AND m.user_id = ? AND m.status = 'ACTIVE' AND m.role IN ('OWNER','TEACHER','ASSISTANT')
         WHERE c.public_id = ? AND (c.workspace_id = ? OR c.workspace_id IS NULL)
           AND (c.owner_teacher_id = ? OR m.id IS NOT NULL) LIMIT 1",
    )
    .bind(auth.user_id)
    .bind(public_id)
    .bind(auth.active_workspace_id)
    .bind(auth.user_id)
    .fetch_optional(&state.db)
    .await?
    .ok_or_else(|| AppError::Forbidden("Bạn không có quyền nhận xét trong lớp này.".into()))
}

#[derive(Debug, Deserialize)]
pub struct CreateStudentCommentRequest {
    pub student_public_id: String,
    pub period_type: Option<String>,
    pub period_key: Option<String>,
    pub title: Option<String>,
    pub comment_date: Option<NaiveDate>,
    pub comment: String,
}

pub async fn create_student_comment(
    State(state): State<AppState>,
    auth: AuthContext,
    Path(class_pub): Path<String>,
    Json(payload): Json<CreateStudentCommentRequest>,
) -> AppResult<Json<ApiResponse<Value>>> {
    let class_id = comment_staff_class(&state, &auth, &class_pub).await?;
    if !is_valid_public_id(&payload.student_public_id) || payload.comment.trim().is_empty() {
        return Err(AppError::Validation(
            "Thiếu học sinh hoặc nội dung nhận xét.".to_string(),
        ));
    }

    let mut tx = state.db.begin().await?;
    let student_id: u64 = sqlx::query_scalar(
        "SELECT u.id FROM users u
         JOIN class_members cm ON cm.user_id = u.id AND cm.class_id = ? AND cm.status = 'ACTIVE' AND cm.role = 'STUDENT'
         WHERE u.public_id = ? LIMIT 1 FOR UPDATE",
    )
    .bind(class_id)
    .bind(&payload.student_public_id)
    .fetch_optional(&mut *tx)
    .await?
    .ok_or_else(|| AppError::NotFound("Không tìm thấy học sinh trong lớp.".to_string()))?;

    let c_pub = new_public_id();
    let p_type = payload
        .period_type
        .as_deref()
        .unwrap_or("MONTHLY")
        .to_ascii_uppercase();
    let p_key = payload
        .period_key
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(String::from)
        .unwrap_or_else(|| Utc::now().format("%Y-%m").to_string());
    let comment = payload.comment.trim();
    let title = payload
        .title
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty());
    if !matches!(
        p_type.as_str(),
        "WEEKLY" | "MONTHLY" | "MID_TERM" | "END_TERM" | "SEMESTER" | "CUSTOM"
    ) || p_key.chars().count() > 100
        || title.is_some_and(|value| value.chars().count() > 200)
        || comment.chars().count() > 10_000
    {
        return Err(AppError::Validation(
            "Loại kỳ hoặc độ dài nội dung nhận xét không hợp lệ.".into(),
        ));
    }

    sqlx::query(
        "INSERT INTO student_comments (public_id, class_id, student_id, teacher_id, period_type, period_key, title, comment_date, comment, created_at, updated_at)
         VALUES (?, ?, ?, ?, ?, ?, ?, COALESCE(?, CURRENT_DATE()), ?, NOW(), NOW()) AS incoming
         ON DUPLICATE KEY UPDATE teacher_id = incoming.teacher_id, period_type = incoming.period_type,
            title = incoming.title, comment_date = incoming.comment_date, comment = incoming.comment, updated_at = NOW()",
    )
    .bind(&c_pub)
    .bind(class_id)
    .bind(student_id)
    .bind(auth.user_id)
    .bind(&p_type)
    .bind(&p_key)
    .bind(title)
    .bind(payload.comment_date)
    .bind(comment)
    .execute(&mut *tx)
    .await?;
    let public_id: String = sqlx::query_scalar(
        "SELECT public_id FROM student_comments WHERE class_id = ? AND student_id = ? AND period_key = ?",
    ).bind(class_id).bind(student_id).bind(p_key).fetch_one(&mut *tx).await?;
    tx.commit().await?;

    record_audit(
        &state.db,
        Some(auth.user_id),
        "STUDENT_COMMENT_SAVED",
        Some("StudentComment"),
        None,
        json!({ "class_public_id": class_pub, "student_public_id": payload.student_public_id }),
        None,
        None,
    )
    .await;

    Ok(Json(ApiResponse::ok(json!({ "public_id": public_id }))))
}

pub async fn class_learning_summary(
    State(state): State<AppState>,
    auth: AuthContext,
    Path(class_pub): Path<String>,
) -> AppResult<Json<ApiResponse<Value>>> {
    auth.require_role("teacher")?;
    let class_id = ensure_teacher_owns_or_staff(&state.db, auth.user_id, &class_pub).await?;

    #[derive(Serialize, FromRow)]
    struct StudentScoreSummary {
        user_public_id: String,
        student_name: String,
        attempts_count: i64,
        avg_quiz_score: Option<Decimal>,
        submissions_count: i64,
        avg_assignment_score: Option<Decimal>,
    }

    let rows = sqlx::query_as::<_, StudentScoreSummary>(
        "SELECT u.public_id AS user_public_id, u.name AS student_name,
                COALESCE(qstat.cnt, 0) AS attempts_count,
                qstat.avg_score AS avg_quiz_score,
                COALESCE(astat.cnt, 0) AS submissions_count,
                astat.avg_score AS avg_assignment_score
         FROM class_members cm
         JOIN users u ON u.id = cm.user_id
         LEFT JOIN (
             SELECT qa.student_id, COUNT(*) AS cnt, AVG(qa.final_score) AS avg_score
             FROM quiz_attempts qa
             JOIN quiz_assignments qas ON qas.id = qa.quiz_assignment_id
             WHERE qas.class_id = ? AND qa.status IN ('SUBMITTED', 'GRADED', 'EXPIRED_SUBMITTED')
             GROUP BY qa.student_id
         ) qstat ON qstat.student_id = cm.user_id
         LEFT JOIN (
             SELECT s.student_id, COUNT(*) AS cnt, AVG(s.score) AS avg_score
             FROM submissions s
             JOIN assignment_publications ap ON ap.id = s.assignment_publication_id
             WHERE ap.class_id = ? AND s.deleted_at IS NULL
             GROUP BY s.student_id
         ) astat ON astat.student_id = cm.user_id
         WHERE cm.class_id = ? AND cm.role = 'STUDENT' AND cm.status = 'ACTIVE'
         ORDER BY u.name ASC",
    )
    .bind(class_id)
    .bind(class_id)
    .bind(class_id)
    .fetch_all(&state.db)
    .await?;

    Ok(Json(ApiResponse::ok(json!({ "students": rows }))))
}

pub async fn unified_dashboard(
    State(state): State<AppState>,
    auth: AuthContext,
) -> AppResult<Json<ApiResponse<Value>>> {
    let role = auth
        .active_workspace_role
        .as_deref()
        .unwrap_or("student")
        .to_ascii_lowercase();

    if role == "teacher" {
        let active_classes: i64 = sqlx::query_scalar(
            "SELECT COUNT(*) FROM classes WHERE owner_teacher_id = ? AND status = 'ACTIVE'",
        )
        .bind(auth.user_id)
        .fetch_one(&state.db)
        .await?;
        let total_quizzes: i64 =
            sqlx::query_scalar("SELECT COUNT(*) FROM quizzes WHERE owner_teacher_id = ?")
                .bind(auth.user_id)
                .fetch_one(&state.db)
                .await?;
        let total_assignments: i64 =
            sqlx::query_scalar("SELECT COUNT(*) FROM assignments WHERE owner_teacher_id = ?")
                .bind(auth.user_id)
                .fetch_one(&state.db)
                .await?;
        let pending_join_requests: i64 = sqlx::query_scalar(
            "SELECT COUNT(*) FROM class_join_requests cjr
             JOIN classes c ON c.id = cjr.class_id
             WHERE c.owner_teacher_id = ? AND cjr.status = 'PENDING'",
        )
        .bind(auth.user_id)
        .fetch_one(&state.db)
        .await?;

        return Ok(Json(ApiResponse::ok(json!({
            "role": "teacher",
            "standalone": true,
            "stats": {
                "active_classes": active_classes,
                "total_quizzes": total_quizzes,
                "total_assignments": total_assignments,
                "pending_join_requests": pending_join_requests
            }
        }))));
    }

    let enrolled_classes: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM class_members cm JOIN classes c ON c.id = cm.class_id
         WHERE cm.user_id = ? AND cm.role = 'STUDENT' AND cm.status = 'ACTIVE' AND c.status = 'ACTIVE'",
    )
    .bind(auth.user_id)
    .fetch_one(&state.db)
    .await?;
    let completed_quizzes: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM quiz_attempts WHERE student_id = ? AND status IN ('SUBMITTED', 'GRADED', 'EXPIRED_SUBMITTED')",
    )
    .bind(auth.user_id)
    .fetch_one(&state.db)
    .await?;
    let submitted_assignments: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM submissions WHERE student_id = ? AND deleted_at IS NULL",
    )
    .bind(auth.user_id)
    .fetch_one(&state.db)
    .await?;

    Ok(Json(ApiResponse::ok(json!({
        "role": "student",
        "standalone": true,
        "stats": {
            "enrolled_classes": enrolled_classes,
            "completed_quizzes": completed_quizzes,
            "submitted_assignments": submitted_assignments
        }
    }))))
}

pub async fn learning_results_overview(
    State(state): State<AppState>,
    auth: AuthContext,
) -> AppResult<Json<ApiResponse<Value>>> {
    let attempts: Vec<Value> = load_student_attempt_results(&state.db, auth.user_id)
        .await?
        .into_iter()
        .map(|attempt| {
            json!({
                "attempt_public_id": attempt.public_id,
                "quiz_title": attempt.quiz_title,
                "class_public_id": attempt.class_public_id,
                "class_name": attempt.class_name,
                "status": attempt.status,
                "final_score": attempt.final_score,
                "submitted_at": attempt.submitted_at,
            })
        })
        .collect();

    #[derive(Serialize, FromRow)]
    struct SubmissionSummaryRow {
        submission_public_id: String,
        assignment_title: String,
        class_public_id: String,
        class_name: String,
        status: String,
        score: Option<Decimal>,
        feedback: Option<String>,
        submitted_at: Option<chrono::DateTime<chrono::Utc>>,
    }

    let submissions = sqlx::query_as::<_, SubmissionSummaryRow>(
        "SELECT s.public_id AS submission_public_id, a.title AS assignment_title,
                c.public_id AS class_public_id, c.name AS class_name,
                s.status,
                CASE WHEN a.type != 'ESSAY' OR s.result_published_at IS NOT NULL THEN s.score END AS score,
                CASE WHEN a.type != 'ESSAY' OR s.result_published_at IS NOT NULL THEN s.feedback END AS feedback,
                s.submitted_at
         FROM submissions s
         JOIN assignment_publications ap ON ap.id = s.assignment_publication_id
         JOIN assignments a ON a.id = ap.assignment_id
         JOIN classes c ON c.id = ap.class_id
         WHERE s.student_id = ? AND s.deleted_at IS NULL
         ORDER BY s.created_at DESC LIMIT 100",
    )
    .bind(auth.user_id)
    .fetch_all(&state.db)
    .await?;

    Ok(Json(ApiResponse::ok(json!({
        "quiz_attempts": attempts,
        "assignment_submissions": submissions
    }))))
}

pub async fn learning_results_by_class(
    State(state): State<AppState>,
    auth: AuthContext,
    Path(class_pub): Path<String>,
) -> AppResult<Json<ApiResponse<Value>>> {
    if !is_valid_public_id(&class_pub) {
        return Err(AppError::NotFound("Không tìm thấy lớp học.".to_string()));
    }
    let class_id: u64 = sqlx::query_scalar(
        "SELECT c.id FROM classes c
         JOIN class_members cm ON cm.class_id = c.id AND cm.user_id = ? AND cm.status = 'ACTIVE'
         WHERE c.public_id = ? LIMIT 1",
    )
    .bind(auth.user_id)
    .bind(&class_pub)
    .fetch_optional(&state.db)
    .await?
    .ok_or_else(|| AppError::Forbidden("Bạn không thuộc lớp học này.".to_string()))?;

    #[derive(Serialize, FromRow)]
    struct CommentItem {
        public_id: String,
        period_type: String,
        period_key: String,
        title: Option<String>,
        comment_date: Option<NaiveDate>,
        comment: Option<String>,
    }

    let comments = sqlx::query_as::<_, CommentItem>(
        "SELECT public_id, period_type, period_key, title, comment_date, comment
         FROM student_comments WHERE class_id = ? AND student_id = ?
         ORDER BY comment_date DESC, id DESC LIMIT 50",
    )
    .bind(class_id)
    .bind(auth.user_id)
    .fetch_all(&state.db)
    .await?;

    Ok(Json(ApiResponse::ok(json!({
        "class_public_id": class_pub,
        "comments": comments
    }))))
}

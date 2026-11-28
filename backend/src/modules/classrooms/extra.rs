use super::{active_class_count, active_class_limit, dashboard};
use crate::app::AppState;
use crate::error::{AppError, AppResult};
use crate::modules::auth::AuthContext;
use crate::modules::examinations::extra::load_student_attempt_results;
use crate::security::audit::record_audit;
use crate::security::crypto::{decrypt_token_compat, encrypt_gcm};
use crate::shared::{ApiResponse, is_valid_public_id, new_public_id};
use axum::extract::{Path, Query, State};
use axum::http::header::CACHE_CONTROL;
use axum::response::IntoResponse;
use axum::routing::{get, patch, post};
use axum::{Json, Router};
use chrono::{Duration, NaiveDate, Utc};
use rand::RngCore;
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use sqlx::{FromRow, MySqlConnection};
use std::collections::BTreeMap;

pub fn extra_router() -> Router<AppState> {
    Router::new()
        .route("/api/v1/classes/{public_id}", patch(update_class))
        .route("/api/v1/classes/{public_id}/archive", post(archive_class))
        .route(
            "/api/v1/classes/{public_id}/unarchive",
            post(unarchive_class),
        )
        .route(
            "/api/v1/classes/{public_id}/invite",
            get(get_invitation).patch(update_invitation),
        )
        .route(
            "/api/v1/classes/{public_id}/invite/restore",
            post(restore_invitation),
        )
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
            "/api/v1/classes/{public_id}/comments/periods",
            get(list_comment_periods),
        )
        .route(
            "/api/v1/classes/{public_id}/comments/bulk",
            post(save_comments_bulk),
        )
        .route(
            "/api/v1/classes/{public_id}/comments/history/{student}",
            get(comment_history),
        )
        .route(
            "/api/v1/classes/{public_id}/learning-summary",
            get(class_learning_summary),
        )
        .route("/api/v1/dashboard", get(dashboard::unified_dashboard))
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
    let class_id = staff_class_in_workspace(&state, &auth, &public_id).await?;

    if let Some(ref n) = payload.name
        && !(2..=150).contains(&n.trim().chars().count())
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

#[derive(Serialize, FromRow)]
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
) -> AppResult<impl IntoResponse> {
    let class_id = staff_class_in_workspace(&state, &auth, &public_id).await?;
    let mut conn = state.db.acquire().await?;
    let inv = current_invitation(&mut conn, class_id)
        .await?
        .map(|inv| show_invitation(&state, inv));
    Ok((
        [(CACHE_CONTROL, "private, no-store")],
        Json(ApiResponse::ok(json!({ "invitation": inv }))),
    ))
}

async fn current_invitation(
    conn: &mut sqlx::MySqlConnection,
    class_id: u64,
) -> AppResult<Option<InvitationDto>> {
    Ok(sqlx::query_as::<_, InvitationDto>(
        "SELECT public_id, token, approval_mode, is_active, max_members, expires_at
         FROM class_invitations WHERE class_id = ?
         ORDER BY id DESC LIMIT 1",
    )
    .bind(class_id)
    .fetch_optional(conn)
    .await?)
}

fn raw_invitation_token(value: &str) -> bool {
    matches!(value.len(), 32 | 64)
        && value
            .bytes()
            .all(|byte| byte.is_ascii_digit() || matches!(byte, b'a'..=b'f'))
}

fn show_invitation(state: &AppState, mut inv: InvitationDto) -> InvitationDto {
    inv.token = inv.token.take().and_then(|stored| {
        if raw_invitation_token(&stored) {
            return Some(stored);
        }
        let (token, _) = decrypt_token_compat(
            &stored,
            state.config.token_encryption_key.as_deref(),
            state.config.legacy_laravel_app_key.as_deref(),
        )
        .ok()?;
        raw_invitation_token(&token).then_some(token)
    });
    inv
}

fn store_invitation_token(state: &AppState, token: &str) -> AppResult<String> {
    if let Some(key) = state.config.token_encryption_key.as_deref() {
        return encrypt_gcm(token, key).map_err(AppError::Internal);
    }
    if state.config.is_production() {
        return Err(AppError::ServiceUnavailable(
            "Lưu liên kết mời cần khóa mã hóa của hệ thống.".into(),
        ));
    }
    Ok(token.to_owned())
}

fn invitation_mode(value: &str) -> AppResult<&'static str> {
    match value.trim().to_ascii_uppercase().as_str() {
        "MANUAL" | "REQUIRE_APPROVAL" => Ok("REQUIRE_APPROVAL"),
        "AUTO" | "AUTO_APPROVE" => Ok("AUTO_APPROVE"),
        _ => Err(AppError::Validation(
            "Chế độ duyệt liên kết mời không hợp lệ.".into(),
        )),
    }
}

#[derive(Deserialize)]
struct InvitationSettings {
    public_id: String,
    approval_mode: String,
    is_active: bool,
    max_members: Option<u32>,
    expires_at: Option<chrono::DateTime<Utc>>,
}

async fn lock_invitation_class(conn: &mut sqlx::MySqlConnection, class: u64) -> AppResult<()> {
    sqlx::query_scalar::<_, u64>("SELECT id FROM classes WHERE id = ? FOR UPDATE")
        .bind(class)
        .fetch_one(conn)
        .await?;
    Ok(())
}

async fn update_invitation(
    State(state): State<AppState>,
    auth: AuthContext,
    Path(class): Path<String>,
    Json(payload): Json<InvitationSettings>,
) -> AppResult<impl IntoResponse> {
    let class_id = staff_class_in_workspace(&state, &auth, &class).await?;
    let mode = invitation_mode(&payload.approval_mode)?;
    if payload
        .max_members
        .is_some_and(|limit| !(1..=1000).contains(&limit))
    {
        return Err(AppError::Validation(
            "Giới hạn thành viên phải từ 1 đến 1000.".into(),
        ));
    }
    let mut tx = state.db.begin().await?;
    lock_invitation_class(&mut tx, class_id).await?;
    let mut current = current_invitation(&mut tx, class_id)
        .await?
        .filter(|invitation| invitation.public_id == payload.public_id)
        .ok_or_else(|| {
            AppError::Conflict("Liên kết đã thay đổi. Vui lòng tải lại cấu hình.".into())
        })?;
    sqlx::query(
        "UPDATE class_invitations SET approval_mode = ?, is_active = ?, max_members = ?, expires_at = ?, updated_at = NOW()
         WHERE class_id = ? AND public_id = ?",
    ).bind(mode).bind(payload.is_active).bind(payload.max_members).bind(payload.expires_at)
     .bind(class_id).bind(&current.public_id).execute(&mut *tx).await?;
    tx.commit().await?;
    current.approval_mode = mode.into();
    current.is_active = i8::from(payload.is_active);
    current.max_members = payload.max_members;
    current.expires_at = payload.expires_at;
    Ok((
        [(CACHE_CONTROL, "private, no-store")],
        Json(ApiResponse::ok(show_invitation(&state, current))),
    ))
}

#[derive(Deserialize)]
struct RestoreInvite {
    token: String,
}

async fn restore_invitation(
    State(state): State<AppState>,
    auth: AuthContext,
    Path(class): Path<String>,
    Json(payload): Json<RestoreInvite>,
) -> AppResult<impl IntoResponse> {
    let class_id = staff_class_in_workspace(&state, &auth, &class).await?;
    if !raw_invitation_token(&payload.token) {
        return Err(AppError::Validation(
            "Liên kết tham gia không hợp lệ.".into(),
        ));
    }
    let mut tx = state.db.begin().await?;
    lock_invitation_class(&mut tx, class_id).await?;
    let mut invitation = current_invitation(&mut tx, class_id)
        .await?
        .ok_or_else(|| AppError::NotFound("Không tìm thấy liên kết mời của lớp.".into()))?;
    let hash = hex::encode(Sha256::digest(payload.token.as_bytes()));
    let matches: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM class_invitations WHERE class_id = ? AND public_id = ? AND token_hash = ?",
    ).bind(class_id).bind(&invitation.public_id).bind(hash).fetch_one(&mut *tx).await?;
    if matches != 1 {
        return Err(AppError::Validation(
            "Liên kết không khớp với liên kết hiện tại của lớp.".into(),
        ));
    }
    let token = store_invitation_token(&state, &payload.token)?;
    sqlx::query("UPDATE class_invitations SET token = ?, updated_at = NOW() WHERE class_id = ? AND public_id = ?")
        .bind(token).bind(class_id).bind(&invitation.public_id).execute(&mut *tx).await?;
    tx.commit().await?;
    invitation.token = Some(payload.token);
    Ok((
        [(CACHE_CONTROL, "private, no-store")],
        Json(ApiResponse::ok(invitation)),
    ))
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
) -> AppResult<impl IntoResponse> {
    let class_id = staff_class_in_workspace(&state, &auth, &public_id).await?;

    let mut raw_bytes = [0u8; 32];
    rand::rngs::OsRng.fill_bytes(&mut raw_bytes);
    let plain_token = hex::encode(raw_bytes);
    let stored_token = store_invitation_token(&state, &plain_token)?;
    let token_hash = hex::encode(Sha256::digest(plain_token.as_bytes()));
    let inv_pub = new_public_id();

    let mut tx = state.db.begin().await?;
    lock_invitation_class(&mut tx, class_id).await?;
    let previous = current_invitation(&mut tx, class_id).await?;
    let approval_mode = invitation_mode(
        payload
            .approval_mode
            .as_deref()
            .or(previous.as_ref().map(|row| row.approval_mode.as_str()))
            .unwrap_or("REQUIRE_APPROVAL"),
    )?;
    let expires_at = payload
        .expires_days
        .filter(|&days| (1..=365).contains(&days))
        .map(|days| Utc::now() + Duration::days(days))
        .or_else(|| previous.as_ref().and_then(|row| row.expires_at));
    let max_members = payload
        .max_members
        .or_else(|| previous.as_ref().and_then(|row| row.max_members));
    let is_active = previous.as_ref().map_or(1, |row| row.is_active);
    sqlx::query(
        "UPDATE class_invitations SET is_active = 0, updated_at = NOW() WHERE class_id = ?",
    )
    .bind(class_id)
    .execute(&mut *tx)
    .await?;

    sqlx::query(
        "INSERT INTO class_invitations (public_id, class_id, token_hash, token, is_active, approval_mode, expires_at, max_members, created_at, updated_at)
         VALUES (?, ?, ?, ?, ?, ?, ?, ?, NOW(), NOW())",
    )
    .bind(&inv_pub)
    .bind(class_id)
    .bind(&token_hash)
    .bind(&stored_token)
    .bind(is_active)
    .bind(approval_mode)
    .bind(expires_at)
    .bind(max_members)
    .execute(&mut *tx)
    .await?;
    tx.commit().await?;

    Ok((
        [(CACHE_CONTROL, "private, no-store")],
        Json(ApiResponse::ok(InvitationDto {
            public_id: inv_pub,
            token: Some(plain_token),
            approval_mode: approval_mode.into(),
            is_active,
            max_members,
            expires_at,
        })),
    ))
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
    let class_id = staff_class_in_workspace(&state, &auth, &public_id).await?;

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
    let class_id = staff_class_in_workspace(state, auth, class_pub).await?;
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

#[derive(Debug, Deserialize)]
pub struct CommentListQuery {
    pub period_key: Option<String>,
}

#[derive(Debug, Serialize, FromRow)]
pub struct CommentPeriodSummary {
    pub period_key: String,
    pub period_type: String,
    pub title: Option<String>,
    pub comment_date: Option<NaiveDate>,
    pub count: i64,
}

pub async fn list_comment_periods(
    State(state): State<AppState>,
    auth: AuthContext,
    Path(class_pub): Path<String>,
) -> AppResult<Json<ApiResponse<Vec<CommentPeriodSummary>>>> {
    let cid = staff_class_in_workspace(&state, &auth, &class_pub).await?;
    let rows = sqlx::query_as::<_, CommentPeriodSummary>(
        "SELECT sc.period_key,
                MAX(sc.period_type) AS period_type,
                MAX(sc.title) AS title,
                MAX(sc.comment_date) AS comment_date,
                COUNT(*) AS count
         FROM student_comments sc
         WHERE sc.class_id = ?
         GROUP BY sc.period_key
         ORDER BY MAX(sc.comment_date) DESC, MAX(sc.created_at) DESC
         LIMIT 200",
    )
    .bind(cid)
    .fetch_all(&state.db)
    .await?;
    Ok(Json(ApiResponse::ok(rows)))
}

pub async fn list_student_comments(
    State(state): State<AppState>,
    auth: AuthContext,
    Path(class_pub): Path<String>,
    Query(query): Query<CommentListQuery>,
) -> AppResult<Json<ApiResponse<Vec<StudentCommentDto>>>> {
    if !is_valid_public_id(&class_pub) {
        return Err(AppError::NotFound("Không tìm thấy lớp học.".to_string()));
    }
    let period_filter = query
        .period_key
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty());

    let rows = if auth.require_role("teacher").is_ok() {
        let cid = staff_class_in_workspace(&state, &auth, &class_pub).await?;
        sqlx::query_as::<_, StudentCommentDto>(
            "SELECT sc.public_id, s.public_id AS student_public_id, s.name AS student_name, t.name AS teacher_name,
                    sc.period_type, sc.period_key, sc.title, sc.comment_date, sc.comment, sc.created_at
             FROM student_comments sc
             JOIN users s ON s.id = sc.student_id
             JOIN users t ON t.id = sc.teacher_id
             WHERE sc.class_id = ? AND (? IS NULL OR sc.period_key = ?)
             ORDER BY sc.comment_date DESC, sc.created_at DESC LIMIT 500",
        )
        .bind(cid)
        .bind(period_filter)
        .bind(period_filter)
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
             WHERE sc.class_id = ? AND sc.student_id = ? AND (? IS NULL OR sc.period_key = ?)
             ORDER BY sc.comment_date DESC, sc.id DESC LIMIT 200",
        )
        .bind(cid)
        .bind(auth.user_id)
        .bind(period_filter)
        .bind(period_filter)
        .fetch_all(&state.db)
        .await?
    };

    Ok(Json(ApiResponse::ok(rows)))
}

pub(super) async fn staff_class_in_workspace(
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
    .ok_or_else(|| AppError::Forbidden("Bạn không có quyền quản lý lớp học này.".into()))
}

#[derive(Debug, Deserialize)]
pub struct CreateStudentCommentRequest {
    pub student_public_id: String,
    pub comment: String,
    #[serde(flatten)]
    period: CommentPeriod,
}

#[derive(Debug, Deserialize)]
struct CommentPeriod {
    period_type: Option<String>,
    period_key: Option<String>,
    title: Option<String>,
    comment_date: Option<NaiveDate>,
}

impl CommentPeriod {
    fn normalized(mut self) -> AppResult<Self> {
        let period_type = self
            .period_type
            .as_deref()
            .unwrap_or("MONTHLY")
            .to_ascii_uppercase();
        let local = Utc::now() + Duration::hours(7);
        let period_key = self
            .period_key
            .take()
            .map(|key| key.trim().to_owned())
            .filter(|key| !key.is_empty())
            .unwrap_or_else(|| local.format("%Y-%m").to_string());
        self.title = self
            .title
            .take()
            .map(|title| title.trim().to_owned())
            .filter(|title| !title.is_empty());
        if !matches!(
            period_type.as_str(),
            "WEEKLY" | "MONTHLY" | "MID_TERM" | "END_TERM" | "SEMESTER" | "CUSTOM"
        ) || period_key.chars().count() > 100
            || self
                .title
                .as_ref()
                .is_some_and(|title| title.chars().count() > 200)
        {
            return Err(AppError::Validation(
                "Loại kỳ hoặc tiêu đề nhận xét không hợp lệ.".into(),
            ));
        }
        self.period_type = Some(period_type);
        self.period_key = Some(period_key);
        self.comment_date = Some(self.comment_date.unwrap_or_else(|| local.date_naive()));
        Ok(self)
    }
}

async fn comment_student(
    conn: &mut MySqlConnection,
    class_id: u64,
    public_id: &str,
) -> AppResult<Option<u64>> {
    Ok(sqlx::query_scalar(
        "SELECT u.id FROM users u
         JOIN class_members cm ON cm.user_id = u.id AND cm.class_id = ? AND cm.status = 'ACTIVE' AND cm.role = 'STUDENT'
         WHERE u.public_id = ? LIMIT 1 FOR UPDATE",
    ).bind(class_id).bind(public_id).fetch_optional(conn).await?)
}

async fn upsert_comment(
    conn: &mut MySqlConnection,
    class: u64,
    teacher: u64,
    student: u64,
    period: &CommentPeriod,
    comment: &str,
) -> AppResult<()> {
    sqlx::query(
        "INSERT INTO student_comments (public_id, class_id, student_id, teacher_id, period_type, period_key, title, comment_date, comment, created_at, updated_at)
         VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, NOW(), NOW()) AS incoming
         ON DUPLICATE KEY UPDATE teacher_id = incoming.teacher_id, period_type = incoming.period_type,
            title = incoming.title, comment_date = incoming.comment_date, comment = incoming.comment, updated_at = NOW()",
    ).bind(new_public_id()).bind(class).bind(student).bind(teacher).bind(&period.period_type)
     .bind(&period.period_key).bind(&period.title).bind(period.comment_date).bind(comment).execute(conn).await?;
    Ok(())
}

pub async fn create_student_comment(
    State(state): State<AppState>,
    auth: AuthContext,
    Path(class_pub): Path<String>,
    Json(payload): Json<CreateStudentCommentRequest>,
) -> AppResult<Json<ApiResponse<Value>>> {
    let class_id = staff_class_in_workspace(&state, &auth, &class_pub).await?;
    let comment = payload.comment.trim();
    if !is_valid_public_id(&payload.student_public_id)
        || comment.is_empty()
        || comment.chars().count() > 10_000
    {
        return Err(AppError::Validation(
            "Thiếu học sinh hoặc nội dung nhận xét.".to_string(),
        ));
    }

    let period = payload.period.normalized()?;
    let mut tx = state.db.begin().await?;
    let student_id = comment_student(&mut tx, class_id, &payload.student_public_id)
        .await?
        .ok_or_else(|| AppError::NotFound("Không tìm thấy học sinh trong lớp.".into()))?;
    upsert_comment(
        &mut tx,
        class_id,
        auth.user_id,
        student_id,
        &period,
        comment,
    )
    .await?;
    let public_id: String = sqlx::query_scalar(
        "SELECT public_id FROM student_comments WHERE class_id = ? AND student_id = ? AND period_key = ?",
    ).bind(class_id).bind(student_id).bind(&period.period_key).fetch_one(&mut *tx).await?;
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

    if notify_comment(&state, class_id, &class_pub, auth.user_id, student_id)
        .await
        .is_err()
    {
        tracing::warn!("Không thể tạo thông báo nhận xét học sinh");
    }
    Ok(Json(ApiResponse::ok(json!({ "public_id": public_id }))))
}

async fn notify_comment(
    state: &AppState,
    class: u64,
    public_id: &str,
    teacher: u64,
    student: u64,
) -> AppResult<()> {
    let mut tx = state.db.begin().await?;
    let active: Option<u64> = sqlx::query_scalar(
        "SELECT id FROM class_members WHERE class_id = ? AND user_id = ? AND role = 'STUDENT'
         AND status = 'ACTIVE' LIMIT 1 FOR UPDATE",
    )
    .bind(class)
    .bind(student)
    .fetch_optional(&mut *tx)
    .await?;
    if active.is_none() {
        return Ok(());
    }
    let action = format!("/student/classes/{public_id}?tab=comments");
    let duplicate: bool = sqlx::query_scalar(
        "SELECT EXISTS(SELECT 1 FROM notification_recipients r JOIN notifications n ON n.id = r.notification_id
         WHERE r.user_id = ? AND n.action_url = ? AND n.type = 'learning'
           AND n.title = 'Nhận xét mới từ giáo viên' AND n.created_at > NOW() - INTERVAL 10 SECOND)",
    ).bind(student).bind(&action).fetch_one(&mut *tx).await?;
    if duplicate {
        return Ok(());
    }
    let id = sqlx::query(
        "INSERT INTO notifications (public_id, created_by, workspace_id, type, priority, title, body, action_url,
            target_type, status, sent_at, total_recipients, read_count, created_at, updated_at)
         SELECT ?, ?, c.workspace_id, 'learning', 'normal', 'Nhận xét mới từ giáo viên',
            'Giáo viên đã lưu nhận xét học tập cho bạn.', ?, 'specific_users', 'SENT', NOW(), 1, 0, NOW(), NOW()
         FROM classes c WHERE c.id = ?",
    ).bind(new_public_id()).bind(teacher).bind(&action).bind(class).execute(&mut *tx).await?.last_insert_id();
    sqlx::query(
        "INSERT INTO notification_recipients (public_id, notification_id, user_id, delivered_at, created_at, updated_at)
         VALUES (?, ?, ?, NOW(), NOW(), NOW())",
    ).bind(new_public_id()).bind(id).bind(student).execute(&mut *tx).await?;
    if crate::modules::notifications::web_push::configuration(&state.config).is_some() {
        crate::modules::notifications::web_push::enqueue(&mut tx, id).await?;
    }
    tx.commit().await?;
    Ok(())
}

#[derive(Deserialize)]
struct BulkComment {
    student_public_id: String,
    comment: String,
}

#[derive(Deserialize)]
struct BulkComments {
    #[serde(flatten)]
    period: CommentPeriod,
    comments: Vec<BulkComment>,
}

async fn save_comments_bulk(
    State(state): State<AppState>,
    auth: AuthContext,
    Path(class): Path<String>,
    Json(payload): Json<BulkComments>,
) -> AppResult<Json<ApiResponse<Value>>> {
    let class_id = staff_class_in_workspace(&state, &auth, &class).await?;
    let period = payload.period.normalized()?;
    if payload.comments.is_empty()
        || payload.comments.len() > 500
        || payload
            .comments
            .iter()
            .any(|item| item.comment.chars().count() > 10_000)
    {
        return Err(AppError::Validation(
            "Chọn từ 1 đến 500 nhận xét hợp lệ.".into(),
        ));
    }
    let entries: BTreeMap<_, _> = payload
        .comments
        .iter()
        .map(|item| (item.student_public_id.as_str(), item.comment.trim()))
        .collect();
    let mut tx = state.db.begin().await?;
    let mut saved = 0;
    for (student, comment) in entries {
        if is_valid_public_id(student)
            && let Some(student_id) = comment_student(&mut tx, class_id, student).await?
        {
            upsert_comment(
                &mut tx,
                class_id,
                auth.user_id,
                student_id,
                &period,
                comment,
            )
            .await?;
            saved += 1;
        }
    }
    tx.commit().await?;
    record_audit(
        &state.db,
        Some(auth.user_id),
        "STUDENT_COMMENT_BULK_SAVED",
        Some("class"),
        Some(class_id),
        json!({"saved_count":saved}),
        None,
        None,
    )
    .await;
    Ok(Json(ApiResponse::ok(
        json!({"saved_count":saved, "period_key":period.period_key}),
    )))
}

async fn comment_history(
    State(state): State<AppState>,
    auth: AuthContext,
    Path((class, student)): Path<(String, String)>,
) -> AppResult<impl IntoResponse> {
    let class_id = staff_class_in_workspace(&state, &auth, &class).await?;
    if !is_valid_public_id(&student) {
        return Err(AppError::NotFound(
            "Không tìm thấy học sinh trong lớp.".into(),
        ));
    }
    let rows = sqlx::query_as::<_, StudentCommentDto>(
        "SELECT sc.public_id, s.public_id AS student_public_id, s.name AS student_name, t.name AS teacher_name,
                sc.period_type, sc.period_key, sc.title, sc.comment_date, sc.comment, sc.created_at
         FROM class_members m JOIN users s ON s.id = m.user_id
         JOIN student_comments sc ON sc.class_id = m.class_id AND sc.student_id = m.user_id
         JOIN users t ON t.id = sc.teacher_id
         WHERE m.class_id = ? AND s.public_id = ? AND m.status = 'ACTIVE' AND m.role = 'STUDENT'
         ORDER BY sc.comment_date DESC, sc.id DESC",
    ).bind(class_id).bind(&student).fetch_all(&state.db).await?;
    Ok((
        [(CACHE_CONTROL, "private, no-store")],
        Json(ApiResponse::ok(rows)),
    ))
}

pub async fn class_learning_summary(
    State(state): State<AppState>,
    auth: AuthContext,
    Path(class_pub): Path<String>,
) -> AppResult<Json<ApiResponse<Value>>> {
    let class_id = staff_class_in_workspace(&state, &auth, &class_pub).await?;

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

    let all_attempts = load_student_attempt_results(&state.db, auth.user_id).await?;
    let quiz_attempts: Vec<_> = all_attempts
        .into_iter()
        .filter(|a| a.class_public_id == class_pub)
        .collect();

    #[derive(Serialize, FromRow)]
    struct ClassAssignmentResult {
        publication_public_id: String,
        title: String,
        assignment_type: String,
        max_score: Decimal,
        due_at: Option<chrono::DateTime<chrono::Utc>>,
        submission_status: Option<String>,
        score: Option<Decimal>,
        feedback: Option<String>,
        submitted_at: Option<chrono::DateTime<chrono::Utc>>,
    }

    let assignments = sqlx::query_as::<_, ClassAssignmentResult>(
        "SELECT ap.public_id AS publication_public_id, a.title, a.type AS assignment_type,
                a.max_score, ap.due_at,
                s.status AS submission_status,
                CASE WHEN a.type = 'ESSAY' AND s.result_published_at IS NULL THEN NULL ELSE s.score END AS score,
                CASE WHEN a.type = 'ESSAY' AND s.result_published_at IS NULL THEN NULL ELSE s.feedback END AS feedback,
                s.submitted_at
         FROM assignment_publications ap
         JOIN assignments a ON a.id = ap.assignment_id
         LEFT JOIN submissions s ON s.assignment_publication_id = ap.id AND s.student_id = ? AND s.deleted_at IS NULL
         WHERE ap.class_id = ? AND ap.status IN ('PUBLISHED', 'CLOSED')
           AND (ap.assignment_scope = 'all' OR EXISTS (
               SELECT 1 FROM assignment_publication_students aps
               WHERE aps.assignment_publication_id = ap.id AND aps.student_id = ?
           ))
         ORDER BY COALESCE(ap.due_at, ap.created_at) DESC",
    )
    .bind(auth.user_id)
    .bind(class_id)
    .bind(auth.user_id)
    .fetch_all(&state.db)
    .await?;

    let now = Utc::now();
    let due_soon_horizon = now + Duration::days(3);
    let mut earned = Decimal::ZERO;
    let mut possible = Decimal::ZERO;
    let mut hw_total: u64 = 0;
    let mut hw_completed: u64 = 0;
    let mut pending_overdue_count: u64 = 0;
    let mut due_soon_count: u64 = 0;
    let mut score_trend: Vec<Value> = Vec::new();

    for a in &assignments {
        if a.assignment_type == "HOMEWORK" {
            hw_total += 1;
            if a.submission_status.is_some() {
                hw_completed += 1;
            } else if let Some(due) = a.due_at {
                if due < now {
                    pending_overdue_count += 1;
                } else if due <= due_soon_horizon {
                    due_soon_count += 1;
                }
            }
        }
        if let Some(sc) = a.score {
            earned += sc;
            possible += a.max_score;
            if a.max_score > Decimal::ZERO {
                let normalized = (sc * Decimal::TEN / a.max_score).round_dp(2);
                score_trend.push(json!({
                    "label": a.title,
                    "kind": a.assignment_type,
                    "score_10": normalized,
                    "date": a.submitted_at.or(a.due_at),
                }));
            }
        }
    }

    for q in &quiz_attempts {
        if let Some(sc) = q.final_score {
            earned += sc;
            possible += q.total_score;
            if q.total_score > Decimal::ZERO {
                let normalized = (sc * Decimal::TEN / q.total_score).round_dp(2);
                score_trend.push(json!({
                    "label": q.quiz_title,
                    "kind": "QUIZ",
                    "score_10": normalized,
                    "date": q.submitted_at,
                }));
            }
        }
    }

    let avg_score_10 = if possible > Decimal::ZERO {
        Some((earned * Decimal::TEN / possible).round_dp(2))
    } else {
        None
    };
    let hw_completion_rate = if hw_total > 0 {
        ((hw_completed as f64 / hw_total as f64) * 100.0).round() as u64
    } else {
        0
    };

    Ok(Json(ApiResponse::ok(json!({
        "class_public_id": class_pub,
        "comments": comments,
        "quiz_attempts": quiz_attempts,
        "assignments": assignments,
        "score_trend": score_trend,
        "stats": {
            "avg_score_10": avg_score_10,
            "hw_completed": hw_completed,
            "hw_total": hw_total,
            "hw_completion_rate": hw_completion_rate,
            "pending_overdue_count": pending_overdue_count,
            "due_soon_count": due_soon_count,
        }
    }))))
}

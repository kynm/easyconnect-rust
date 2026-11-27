use crate::app::AppState;
use crate::error::{AppError, AppResult};
use crate::modules::auth::{
    AuthContext, AuthUserDto, LoginRequest, LoginResponse, create_session_and_cookie,
    issue_recovery_code, new_session_owner,
};
use crate::security::audit::record_audit;
use crate::security::password::{hash_password, verify_password};
use crate::shared::{ApiResponse, is_valid_public_id, new_public_id};
use axum::Router;
use axum::body::Body;
use axum::extract::{Multipart, Path, State};
use axum::http::HeaderMap;
use axum::http::header::{CACHE_CONTROL, CONTENT_TYPE, USER_AGENT};
use axum::http::{HeaderValue, StatusCode};
use axum::response::IntoResponse;
use axum::routing::{get, patch, post};
use axum::{Json, body::Bytes};
use chrono::{Duration, Utc};
use image::ImageFormat;
use rand::RngCore;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use sqlx::FromRow;
use std::io::Cursor;
use std::path::PathBuf;
use subtle::ConstantTimeEq;
use tokio::fs;
use validator::Validate;

pub fn security_router() -> Router<AppState> {
    Router::new()
        .route("/api/v1/admin/login", post(admin_login))
        .route("/api/v1/onboarding", post(complete_onboarding))
        .route("/api/v1/account/security", get(get_account_security))
        .route(
            "/api/v1/account/security/password",
            post(change_account_password),
        )
        .route(
            "/api/v1/account/security/recovery-code",
            post(regenerate_recovery_code),
        )
        .route(
            "/api/v1/auth/recover-account",
            post(recover_account_offline),
        )
        .route("/api/v1/auth/forgot-password", post(forgot_password))
        .route("/api/v1/auth/reset-password", post(reset_password))
        .route("/api/v1/me/name", patch(update_profile_name))
        .route("/api/v1/me/avatar", post(upload_avatar))
        .route("/api/v1/avatars/{public_id}", get(serve_avatar))
}

pub async fn admin_login(
    State(state): State<AppState>,
    jar: axum_extra::extract::cookie::CookieJar,
    headers: HeaderMap,
    Json(payload): Json<LoginRequest>,
) -> AppResult<(
    axum_extra::extract::cookie::CookieJar,
    Json<ApiResponse<LoginResponse>>,
)> {
    payload
        .validate()
        .map_err(|e| AppError::Validation(e.to_string()))?;

    let ident = payload.identifier.trim().to_ascii_lowercase();
    #[derive(FromRow)]
    struct AdminUserRow {
        id: u64,
        password: Option<String>,
        default_role: Option<String>,
        status: String,
    }

    let user = sqlx::query_as::<_, AdminUserRow>(
        "SELECT id, password, default_role, status
         FROM users WHERE LOWER(username) = ? OR LOWER(email) = ? LIMIT 1",
    )
    .bind(&ident)
    .bind(&ident)
    .fetch_optional(&state.db)
    .await?
    .ok_or_else(|| AppError::Unauthorized("Thông tin đăng nhập không đúng.".to_string()))?;

    if !user.status.eq_ignore_ascii_case("ACTIVE") {
        return Err(AppError::Forbidden("Tài khoản đã bị tạm khóa.".to_string()));
    }
    let is_adm = matches!(
        user.default_role.as_deref(),
        Some("SUPER_ADMIN" | "ADMIN" | "FINANCE_ADMIN" | "SUPPORT_ADMIN" | "VIEWER")
    );
    if !is_adm {
        return Err(AppError::Forbidden(
            "Tài khoản không có quyền truy cập cổng quản trị.".to_string(),
        ));
    }

    let stored_hash = user
        .password
        .as_deref()
        .ok_or_else(|| AppError::Unauthorized("Thông tin đăng nhập không đúng.".to_string()))?;
    if !verify_password(&payload.password, stored_hash) {
        return Err(AppError::Unauthorized(
            "Thông tin đăng nhập không đúng.".to_string(),
        ));
    }

    let ua = headers
        .get(USER_AGENT)
        .and_then(|v| v.to_str().ok())
        .map(|s| s.chars().take(500).collect::<String>());
    let (cookie, resp) =
        create_session_and_cookie(&state, user.id, ua.as_deref(), payload.remember).await?;

    record_audit(
        &state.db,
        Some(user.id),
        "ADMIN_LOGIN_RUST",
        Some("User"),
        Some(user.id),
        json!({ "role": user.default_role }),
        None,
        ua.as_deref(),
    )
    .await;

    Ok((jar.add(cookie), Json(ApiResponse::ok(resp))))
}

#[derive(Debug, Deserialize)]
pub struct OnboardingRequest {
    pub role: String,
    pub name: Option<String>,
}

pub async fn complete_onboarding(
    State(state): State<AppState>,
    auth: AuthContext,
    Json(payload): Json<OnboardingRequest>,
) -> AppResult<Json<ApiResponse<AuthUserDto>>> {
    let role_upper = payload.role.trim().to_ascii_uppercase();
    if role_upper != "TEACHER" && role_upper != "STUDENT" {
        return Err(AppError::Validation(
            "Vai trò onboarding chỉ có thể là TEACHER hoặc STUDENT.".to_string(),
        ));
    }

    let mut tx = state.db.begin().await?;
    sqlx::query(
        "UPDATE users
         SET default_role = ?,
             name = COALESCE(NULLIF(?, ''), name),
             onboarding_completed_at = COALESCE(onboarding_completed_at, NOW()),
             updated_at = NOW()
         WHERE id = ?",
    )
    .bind(&role_upper)
    .bind(payload.name.as_deref().map(str::trim))
    .bind(auth.user_id)
    .execute(&mut *tx)
    .await?;

    // Ensure user has an active workspace with this role
    let existing_ws_pub: Option<String> = sqlx::query_scalar(
        "SELECT w.public_id
         FROM workspaces w
         JOIN workspace_members wm ON wm.workspace_id = w.id AND wm.user_id = ? AND wm.status = 'ACTIVE'
         JOIN workspace_member_roles wmr ON wmr.workspace_member_id = wm.id AND wmr.status = 'ACTIVE' AND LOWER(wmr.role) = ?
         WHERE w.status = 'ACTIVE' LIMIT 1",
    )
    .bind(auth.user_id)
    .bind(role_upper.to_ascii_lowercase())
    .fetch_optional(&mut *tx)
    .await?;

    let ws_pub = if let Some(pub_id) = existing_ws_pub {
        pub_id
    } else {
        let label_name = payload
            .name
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .unwrap_or(&auth.name);
        let ws_pub = new_public_id();
        let ws_name = if role_upper == "TEACHER" {
            format!("Không gian giảng dạy - {label_name}")
        } else {
            format!("Không gian học tập - {label_name}")
        };
        let ws_id = sqlx::query(
            "INSERT INTO workspaces (public_id, name, status, legacy_owner_id, created_at, updated_at)
             VALUES (?, ?, 'ACTIVE', ?, NOW(), NOW())",
        )
        .bind(&ws_pub)
        .bind(&ws_name)
        .bind(auth.user_id)
        .execute(&mut *tx)
        .await?
        .last_insert_id();

        let wm_pub = new_public_id();
        let wm_id = sqlx::query(
            "INSERT INTO workspace_members (public_id, user_id, workspace_id, status, created_at, updated_at)
             VALUES (?, ?, ?, 'ACTIVE', NOW(), NOW())",
        )
        .bind(&wm_pub)
        .bind(auth.user_id)
        .bind(ws_id)
        .execute(&mut *tx)
        .await?
        .last_insert_id();

        let wmr_pub = new_public_id();
        sqlx::query(
            "INSERT INTO workspace_member_roles (public_id, workspace_member_id, role, profile_user_id, status, created_at, updated_at)
             VALUES (?, ?, ?, ?, 'ACTIVE', NOW(), NOW())",
        )
        .bind(&wmr_pub)
        .bind(wm_id)
        .bind(&role_upper)
        .bind(auth.user_id)
        .execute(&mut *tx)
        .await?;

        ws_pub
    };

    if let Some(ref sid) = auth.session_id {
        sqlx::query(
            "UPDATE ec_sessions SET active_workspace_public_id = ?, active_workspace_role = ?, last_activity_at = UTC_TIMESTAMP()
             WHERE id = ?",
        )
        .bind(&ws_pub)
        .bind(role_upper.to_ascii_lowercase())
        .bind(sid)
        .execute(&mut *tx)
        .await?;
    }

    tx.commit().await?;

    let (_, resp) = new_session_owner(
        &state,
        auth.user_id,
        auth.session_id,
        Some(ws_pub),
        Some(role_upper.to_ascii_lowercase()),
    )
    .await?;

    Ok(Json(ApiResponse::ok(resp)))
}

pub async fn get_account_security(
    State(state): State<AppState>,
    auth: AuthContext,
) -> AppResult<Json<ApiResponse<Value>>> {
    #[derive(FromRow)]
    struct SecRow {
        password: Option<String>,
        email: Option<String>,
        email_verified_at: Option<chrono::DateTime<chrono::Utc>>,
        recovery_code_hash: Option<String>,
        google_sub: Option<String>,
    }

    let sec = sqlx::query_as::<_, SecRow>(
        "SELECT password, email, email_verified_at, recovery_code_hash, google_sub FROM users WHERE id = ? LIMIT 1",
    )
    .bind(auth.user_id)
    .fetch_one(&state.db)
    .await?;

    #[derive(Serialize, FromRow)]
    struct ExtIdRow {
        provider: String,
        email: Option<String>,
        name: Option<String>,
        linked_at: Option<chrono::DateTime<chrono::Utc>>,
    }
    let identities = sqlx::query_as::<_, ExtIdRow>(
        "SELECT provider, email, name, linked_at FROM easyconnect_external_identities WHERE user_id = ?",
    )
    .bind(auth.user_id)
    .fetch_all(&state.db)
    .await?;

    Ok(Json(ApiResponse::ok(json!({
        "has_password": sec.password.as_deref().is_some_and(|p| !p.is_empty()),
        "email": sec.email,
        "email_verified_at": sec.email_verified_at,
        "has_recovery_code": sec.recovery_code_hash.as_deref().is_some_and(|r| !r.is_empty()),
        "google_linked": sec.google_sub.is_some() || identities.iter().any(|i| i.provider == "google"),
        "external_identities": identities
    }))))
}

#[derive(Debug, Deserialize, Validate)]
pub struct ChangePasswordRequest {
    pub current_password: Option<String>,
    #[validate(length(min = 8, max = 128))]
    pub new_password: String,
}

pub async fn change_account_password(
    State(state): State<AppState>,
    auth: AuthContext,
    Json(payload): Json<ChangePasswordRequest>,
) -> AppResult<Json<ApiResponse<Value>>> {
    payload
        .validate()
        .map_err(|e| AppError::Validation(e.to_string()))?;

    let existing_pw: Option<String> =
        sqlx::query_scalar("SELECT password FROM users WHERE id = ? LIMIT 1")
            .bind(auth.user_id)
            .fetch_optional(&state.db)
            .await?
            .flatten();

    if let Some(ref hash) = existing_pw
        && !hash.is_empty()
    {
        let curr = payload.current_password.as_deref().unwrap_or("");
        if !verify_password(curr, hash) {
            return Err(AppError::Unauthorized(
                "Mật khẩu hiện tại không chính xác.".to_string(),
            ));
        }
    }

    let new_hash = hash_password(&payload.new_password).map_err(AppError::Internal)?;
    sqlx::query("UPDATE users SET password = ?, updated_at = NOW() WHERE id = ?")
        .bind(&new_hash)
        .bind(auth.user_id)
        .execute(&state.db)
        .await?;

    // Revoke other active sessions for account hygiene
    if let Some(ref sid) = auth.session_id {
        let _ = sqlx::query("DELETE FROM ec_sessions WHERE user_id = ? AND id <> ?")
            .bind(auth.user_id)
            .bind(sid)
            .execute(&state.db)
            .await;
    }

    record_audit(
        &state.db,
        Some(auth.user_id),
        "ACCOUNT_PASSWORD_CHANGED",
        Some("User"),
        Some(auth.user_id),
        json!({}),
        None,
        None,
    )
    .await;

    Ok(Json(ApiResponse::ok(json!({ "password_updated": true }))))
}

pub async fn regenerate_recovery_code(
    State(state): State<AppState>,
    auth: AuthContext,
) -> AppResult<Json<ApiResponse<Value>>> {
    let (plain, hash) = issue_recovery_code();
    sqlx::query("UPDATE users SET recovery_code_hash = ?, updated_at = NOW() WHERE id = ?")
        .bind(&hash)
        .bind(auth.user_id)
        .execute(&state.db)
        .await?;

    record_audit(
        &state.db,
        Some(auth.user_id),
        "RECOVERY_CODE_REGENERATED",
        Some("User"),
        Some(auth.user_id),
        json!({}),
        None,
        None,
    )
    .await;

    Ok(Json(ApiResponse::ok(json!({ "recovery_code": plain }))))
}

#[derive(Debug, Deserialize, Validate)]
pub struct RecoverOfflineRequest {
    #[validate(length(min = 3, max = 191))]
    pub identifier: String,
    #[validate(length(min = 8, max = 64))]
    pub recovery_code: String,
    #[validate(length(min = 8, max = 128))]
    pub new_password: String,
}

pub async fn recover_account_offline(
    State(state): State<AppState>,
    Json(payload): Json<RecoverOfflineRequest>,
) -> AppResult<Json<ApiResponse<Value>>> {
    payload
        .validate()
        .map_err(|e| AppError::Validation(e.to_string()))?;

    let ident = payload.identifier.trim().to_ascii_lowercase();
    #[derive(FromRow)]
    struct RecRow {
        id: u64,
        recovery_code_hash: Option<String>,
    }
    let user = sqlx::query_as::<_, RecRow>(
        "SELECT id, recovery_code_hash FROM users WHERE LOWER(username) = ? OR LOWER(email) = ? LIMIT 1",
    )
    .bind(&ident)
    .bind(&ident)
    .fetch_optional(&state.db)
    .await?;

    let Some(u) = user else {
        return Err(AppError::Unauthorized(
            "Thông tin khôi phục tài khoản không khớp.".to_string(),
        ));
    };
    let Some(ref stored_hash) = u.recovery_code_hash else {
        return Err(AppError::Unauthorized(
            "Tài khoản chưa kích hoạt mã khôi phục ngoại tuyến.".to_string(),
        ));
    };
    let submitted_hash = hex::encode(Sha256::digest(
        payload.recovery_code.trim().to_ascii_uppercase().as_bytes(),
    ));
    let matches_code = submitted_hash == *stored_hash
        || verify_password(payload.recovery_code.trim(), stored_hash);
    if !matches_code {
        return Err(AppError::Unauthorized(
            "Mã khôi phục tài khoản không chính xác.".to_string(),
        ));
    }

    let new_pw_hash = hash_password(&payload.new_password).map_err(AppError::Internal)?;
    let (next_code, next_hash) = issue_recovery_code();
    sqlx::query(
        "UPDATE users SET password = ?, recovery_code_hash = ?, updated_at = NOW() WHERE id = ?",
    )
    .bind(&new_pw_hash)
    .bind(&next_hash)
    .bind(u.id)
    .execute(&state.db)
    .await?;

    let _ = sqlx::query("DELETE FROM ec_sessions WHERE user_id = ?")
        .bind(u.id)
        .execute(&state.db)
        .await;

    record_audit(
        &state.db,
        Some(u.id),
        "ACCOUNT_RECOVERED_OFFLINE",
        Some("User"),
        Some(u.id),
        json!({}),
        None,
        None,
    )
    .await;

    Ok(Json(ApiResponse::ok(json!({
        "recovered": true,
        "new_recovery_code": next_code
    }))))
}

#[derive(Debug, Deserialize, Validate)]
pub struct ForgotPasswordRequest {
    #[validate(email, length(max = 191))]
    pub email: String,
}

pub async fn forgot_password(
    State(state): State<AppState>,
    Json(payload): Json<ForgotPasswordRequest>,
) -> AppResult<Json<ApiResponse<Value>>> {
    let payload = ForgotPasswordRequest {
        email: payload.email.trim().to_ascii_lowercase(),
    };
    payload
        .validate()
        .map_err(|_| AppError::Validation("Email không hợp lệ.".into()))?;
    let mail = state.config.smtp_mail.clone().ok_or_else(|| {
        AppError::ServiceUnavailable("Hiện chưa thể gửi thư. Bạn có thể dùng mã khôi phục.".into())
    })?;
    let email = payload.email;
    let response = Json(ApiResponse::ok(json!({
        "submitted": true,
        "message": "Nếu email đã được xác minh, hãy kiểm tra hộp thư để nhận liên kết đặt lại mật khẩu."
    })));
    let mut tx = state.db.begin().await?;
    let Some(uid) = password_reset_user(&mut tx, &email).await? else {
        return Ok(response);
    };
    let recently_sent: bool = sqlx::query_scalar(
        "SELECT EXISTS(SELECT 1 FROM password_reset_tokens
         WHERE email = ? AND created_at > NOW() - INTERVAL 60 SECOND)",
    )
    .bind(&email)
    .fetch_one(&mut *tx)
    .await?;
    if recently_sent {
        return Ok(response);
    }

    let mut raw = [0u8; 32];
    rand::rngs::OsRng.fill_bytes(&mut raw);
    let token = hex::encode(raw);
    let token_hash = hex::encode(Sha256::digest(token.as_bytes()));
    sqlx::query(
        "INSERT INTO password_reset_tokens (email, token, created_at)
         VALUES (?, ?, NOW()) ON DUPLICATE KEY UPDATE token = VALUES(token), created_at = NOW()",
    )
    .bind(&email)
    .bind(&token_hash)
    .execute(&mut *tx)
    .await?;
    tx.commit().await?;

    tokio::spawn(async move {
        if mail
            .send_password_reset(&state.config.app_url, &email, &token)
            .await
            .is_err()
        {
            tracing::warn!("password reset mail delivery failed");
        } else {
            record_audit(
                &state.db,
                Some(uid),
                "PASSWORD_RESET_REQUESTED",
                Some("User"),
                Some(uid),
                json!({}),
                None,
                None,
            )
            .await;
        }
    });
    Ok(response)
}

async fn password_reset_user(
    db: &mut sqlx::MySqlConnection,
    email: &str,
) -> AppResult<Option<u64>> {
    Ok(sqlx::query_scalar(
        "SELECT id FROM users WHERE email = ? AND email_verified_at IS NOT NULL
         AND status = 'ACTIVE' LIMIT 1 FOR UPDATE",
    )
    .bind(email)
    .fetch_optional(db)
    .await?)
}

#[derive(Debug, Deserialize, Validate)]
pub struct ResetPasswordRequest {
    #[validate(length(max = 191))]
    pub email: String,
    #[validate(length(min = 1, max = 128))]
    pub token: String,
    #[validate(length(min = 8, max = 128))]
    pub new_password: String,
}

pub async fn reset_password(
    State(state): State<AppState>,
    Json(payload): Json<ResetPasswordRequest>,
) -> AppResult<Json<ApiResponse<Value>>> {
    payload
        .validate()
        .map_err(|e| AppError::Validation(e.to_string()))?;

    let email = payload.email.trim().to_ascii_lowercase();
    let mut tx = state.db.begin().await?;
    let invalid_link =
        || AppError::Validation("Liên kết đặt lại mật khẩu không hợp lệ hoặc đã hết hạn.".into());
    let uid = password_reset_user(&mut tx, &email)
        .await?
        .ok_or_else(invalid_link)?;

    #[derive(FromRow)]
    struct ResetRow {
        token: String,
        created_at: Option<chrono::DateTime<Utc>>,
    }
    let row = sqlx::query_as::<_, ResetRow>(
        "SELECT token, created_at FROM password_reset_tokens WHERE email = ? FOR UPDATE",
    )
    .bind(&email)
    .fetch_optional(&mut *tx)
    .await?
    .ok_or_else(invalid_link)?;

    let expired = row
        .created_at
        .map(|c| Utc::now().signed_duration_since(c) >= Duration::minutes(60))
        .unwrap_or(true);
    if expired {
        return Err(invalid_link());
    }

    let pw_hash = tokio::task::spawn_blocking(move || {
        let raw = payload.token.trim();
        let token_hash = hex::encode(Sha256::digest(raw.as_bytes()));
        if !bool::from(row.token.as_bytes().ct_eq(token_hash.as_bytes()))
            && !verify_password(raw, &row.token)
        {
            return Err(invalid_link());
        }
        hash_password(&payload.new_password).map_err(AppError::Internal)
    })
    .await
    .map_err(|err| AppError::Internal(err.into()))??;
    sqlx::query("UPDATE users SET password = ?, remember_token = NULL, recovery_code_hash = NULL, updated_at = NOW() WHERE id = ?")
        .bind(&pw_hash)
        .bind(uid)
        .execute(&mut *tx)
        .await?;
    sqlx::query("DELETE FROM password_reset_tokens WHERE email = ?")
        .bind(&email)
        .execute(&mut *tx)
        .await?;
    sqlx::query("DELETE FROM ec_sessions WHERE user_id = ?")
        .bind(uid)
        .execute(&mut *tx)
        .await?;
    sqlx::query("DELETE FROM sessions WHERE user_id = ?")
        .bind(uid)
        .execute(&mut *tx)
        .await?;
    sqlx::query(
        "DELETE FROM personal_access_tokens WHERE tokenable_id = ? AND tokenable_type IN (?, ?)",
    )
    .bind(uid)
    .bind(r"App\Domain\Identity\Models\User")
    .bind(r"App\Models\User")
    .execute(&mut *tx)
    .await?;
    tx.commit().await?;
    record_audit(
        &state.db,
        Some(uid),
        "USER_PASSWORD_RECOVERED",
        Some("User"),
        Some(uid),
        json!({}),
        None,
        None,
    )
    .await;

    Ok(Json(ApiResponse::ok(json!({ "reset": true }))))
}

#[derive(Debug, Deserialize)]
pub struct UpdateNameRequest {
    pub name: String,
}

pub async fn update_profile_name(
    State(state): State<AppState>,
    auth: AuthContext,
    Json(payload): Json<UpdateNameRequest>,
) -> AppResult<Json<ApiResponse<Value>>> {
    let trimmed = payload.name.trim();
    if trimmed.len() < 2 || trimmed.len() > 100 {
        return Err(AppError::Validation(
            "Họ tên phải từ 2 đến 100 ký tự.".to_string(),
        ));
    }
    sqlx::query("UPDATE users SET name = ?, updated_at = NOW() WHERE id = ?")
        .bind(trimmed)
        .bind(auth.user_id)
        .execute(&state.db)
        .await?;
    Ok(Json(ApiResponse::ok(json!({ "name": trimmed }))))
}

pub async fn upload_avatar(
    State(state): State<AppState>,
    auth: AuthContext,
    mut multipart: Multipart,
) -> AppResult<Json<ApiResponse<Value>>> {
    let mut raw: Option<Bytes> = None;
    while let Some(field) = multipart
        .next_field()
        .await
        .map_err(|e| AppError::Validation(format!("Multipart error: {e}")))?
    {
        if matches!(field.name(), Some("avatar" | "file")) {
            let data = field
                .bytes()
                .await
                .map_err(|e| AppError::Validation(format!("Read error: {e}")))?;
            if data.len() > 5 * 1024 * 1024 {
                return Err(AppError::Validation(
                    "Ảnh đại diện tối đa 5 MiB.".to_string(),
                ));
            }
            raw = Some(data);
        }
    }
    let data = raw.ok_or_else(|| AppError::Validation("Thiếu trường ảnh `avatar`.".to_string()))?;

    // Re-encode safely via `image` crate (strips EXIF, validates real raster format)
    let img = image::load_from_memory(&data).map_err(|_| {
        AppError::Validation("Ảnh đại diện không đúng định dạng PNG/JPEG/WebP.".to_string())
    })?;
    let resized = img.thumbnail(256, 256);
    let mut out_bytes = Vec::new();
    resized
        .write_to(&mut Cursor::new(&mut out_bytes), ImageFormat::Png)
        .map_err(|e| AppError::Internal(anyhow::anyhow!("Không thể mã hóa lại ảnh PNG: {e}")))?;

    let rel_path = format!("avatars/{}.png", auth.public_id);
    let full_path = PathBuf::from(&state.config.storage_dir).join(&rel_path);
    if let Some(parent) = full_path.parent() {
        fs::create_dir_all(parent)
            .await
            .map_err(|e| AppError::Internal(anyhow::anyhow!("Avatar dir error: {e}")))?;
    }
    fs::write(&full_path, &out_bytes)
        .await
        .map_err(|e| AppError::Internal(anyhow::anyhow!("Avatar write error: {e}")))?;

    let avatar_url = format!("/api/v1/avatars/{}", auth.public_id);
    sqlx::query("UPDATE users SET avatar_url = ?, updated_at = NOW() WHERE id = ?")
        .bind(&avatar_url)
        .bind(auth.user_id)
        .execute(&state.db)
        .await?;

    Ok(Json(ApiResponse::ok(json!({ "avatar_url": avatar_url }))))
}

pub async fn serve_avatar(
    State(state): State<AppState>,
    Path(public_id): Path<String>,
) -> AppResult<impl IntoResponse> {
    if !is_valid_public_id(&public_id) {
        return Err(AppError::NotFound(
            "Không tìm thấy ảnh đại diện.".to_string(),
        ));
    }
    let full_path =
        PathBuf::from(&state.config.storage_dir).join(format!("avatars/{public_id}.png"));
    let bytes = fs::read(&full_path)
        .await
        .map_err(|_| AppError::NotFound("Không tìm thấy ảnh đại diện.".to_string()))?;

    Ok((
        StatusCode::OK,
        [
            (CONTENT_TYPE, HeaderValue::from_static("image/png")),
            (
                CACHE_CONTROL,
                HeaderValue::from_static("public, max-age=3600"),
            ),
        ],
        Body::from(bytes),
    ))
}

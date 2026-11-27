use crate::app::AppState;
use crate::error::{AppError, AppResult};
use crate::modules::auth::{LoginResponse, create_session_and_cookie, issue_recovery_code};
use crate::security::audit::record_audit;
use crate::shared::{ApiResponse, new_public_id};
use axum::extract::{Query, State};
use axum::routing::{get, post};
use axum::{Json, Router};
use axum_extra::extract::cookie::CookieJar;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use sqlx::FromRow;

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/api/v1/auth/google/url", get(google_login_url))
        .route("/api/v1/auth/google/callback", post(google_callback))
        .route("/api/v1/auth/exchange", get(exchange_tenant_sso_token))
}

#[derive(Debug, Serialize)]
pub struct GoogleAuthUrlResponse {
    pub authorization_url: String,
    pub state: String,
}

/// Returns Google OAuth 2.0 authorization URL with minimal OIDC scopes (`openid email profile`).
/// Never requests Google Drive scopes during login.
pub async fn google_login_url(
    State(state): State<AppState>,
) -> AppResult<Json<ApiResponse<GoogleAuthUrlResponse>>> {
    let client_id = state.config.google_client_id.as_deref().ok_or_else(|| {
        AppError::ServiceUnavailable("Google OAuth chưa được cấu hình.".to_string())
    })?;
    let redirect_uri = state.config.google_redirect_uri.as_deref().ok_or_else(|| {
        AppError::ServiceUnavailable("GOOGLE_REDIRECT_URI chưa được cấu hình.".to_string())
    })?;

    let oauth_state = new_public_id();
    let url = format!(
        "https://accounts.google.com/o/oauth2/v2/auth?client_id={}&redirect_uri={}&response_type=code&scope=openid%20email%20profile&state={}&prompt=select_account",
        url_encode(client_id),
        url_encode(redirect_uri),
        url_encode(&oauth_state),
    );

    Ok(Json(ApiResponse::ok(GoogleAuthUrlResponse {
        authorization_url: url,
        state: oauth_state,
    })))
}

#[derive(Debug, Deserialize)]
pub struct GoogleCallbackRequest {
    pub code: String,
    pub redirect_uri: Option<String>,
}

#[derive(Debug, Deserialize)]
struct GoogleTokenResp {
    access_token: String,
}

#[derive(Debug, Deserialize)]
struct GoogleUserInfo {
    sub: String,
    email: Option<String>,
    email_verified: Option<bool>,
    name: Option<String>,
    picture: Option<String>,
}

pub async fn google_callback(
    State(state): State<AppState>,
    jar: CookieJar,
    Json(payload): Json<GoogleCallbackRequest>,
) -> AppResult<(CookieJar, Json<ApiResponse<LoginResponse>>)> {
    let client_id = state.config.google_client_id.as_deref().ok_or_else(|| {
        AppError::ServiceUnavailable("Google OAuth chưa được cấu hình.".to_string())
    })?;
    let client_secret = state
        .config
        .google_client_secret
        .as_deref()
        .ok_or_else(|| {
            AppError::ServiceUnavailable("GOOGLE_CLIENT_SECRET chưa được cấu hình.".to_string())
        })?;
    let redirect_uri = payload
        .redirect_uri
        .as_deref()
        .or(state.config.google_redirect_uri.as_deref())
        .ok_or_else(|| {
            AppError::ServiceUnavailable("GOOGLE_REDIRECT_URI chưa được cấu hình.".to_string())
        })?;

    let http = reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(12))
        .build()
        .map_err(|e| AppError::Internal(anyhow::anyhow!("HTTP client error: {e}")))?;

    let token_res = http
        .post("https://oauth2.googleapis.com/token")
        .form(&[
            ("code", payload.code.trim()),
            ("client_id", client_id),
            ("client_secret", client_secret),
            ("redirect_uri", redirect_uri),
            ("grant_type", "authorization_code"),
        ])
        .send()
        .await
        .map_err(|e| AppError::BadGateway(format!("Không thể kết nối Google OAuth: {e}")))?;

    if !token_res.status().is_success() {
        return Err(AppError::Unauthorized(
            "Mã xác thực Google không hợp lệ hoặc đã hết hạn.".to_string(),
        ));
    }

    let tokens: GoogleTokenResp = token_res
        .json()
        .await
        .map_err(|_| AppError::BadGateway("Phản hồi Google token không hợp lệ.".to_string()))?;

    let info_res = http
        .get("https://openidconnect.googleapis.com/v1/userinfo")
        .bearer_auth(&tokens.access_token)
        .send()
        .await
        .map_err(|e| AppError::BadGateway(format!("Lỗi tải Google UserInfo: {e}")))?;

    if !info_res.status().is_success() {
        return Err(AppError::Unauthorized(
            "Không thể xác minh danh tính Google.".to_string(),
        ));
    }

    let profile: GoogleUserInfo = info_res
        .json()
        .await
        .map_err(|_| AppError::BadGateway("Phản hồi Google UserInfo không hợp lệ.".to_string()))?;

    let existing_uid: Option<u64> = sqlx::query_scalar(
        "SELECT user_id FROM easyconnect_external_identities WHERE provider = 'google' AND provider_sub = ? LIMIT 1",
    )
    .bind(&profile.sub)
    .fetch_optional(&state.db)
    .await?;

    let user_id = if let Some(uid) = existing_uid {
        uid
    } else if let Some(uid) =
        sqlx::query_scalar::<_, u64>("SELECT id FROM users WHERE google_sub = ? LIMIT 1")
            .bind(&profile.sub)
            .fetch_optional(&state.db)
            .await?
    {
        uid
    } else {
        // Match verified email if present
        let matched_by_email = if profile.email_verified == Some(true)
            && let Some(ref em) = profile.email
        {
            sqlx::query_scalar::<_, u64>("SELECT id FROM users WHERE LOWER(email) = ? LIMIT 1")
                .bind(em.to_ascii_lowercase())
                .fetch_optional(&state.db)
                .await?
        } else {
            None
        };

        let uid = if let Some(uid) = matched_by_email {
            sqlx::query("UPDATE users SET google_sub = COALESCE(google_sub, ?), email_verified_at = COALESCE(email_verified_at, NOW()), updated_at = NOW() WHERE id = ?")
                .bind(&profile.sub)
                .bind(uid)
                .execute(&state.db)
                .await?;
            uid
        } else {
            let user_pub = new_public_id();
            let display = profile
                .name
                .as_deref()
                .filter(|s| !s.trim().is_empty())
                .unwrap_or("Người dùng Google");
            let (_, rec_hash) = issue_recovery_code();
            sqlx::query(
                "INSERT INTO users (public_id, google_sub, name, email, avatar_url, email_verified_at, recovery_code_hash, status, created_at, updated_at)
                 VALUES (?, ?, ?, ?, ?, NOW(), ?, 'ACTIVE', NOW(), NOW())",
            )
            .bind(&user_pub)
            .bind(&profile.sub)
            .bind(display)
            .bind(profile.email.as_deref())
            .bind(profile.picture.as_deref())
            .bind(&rec_hash)
            .execute(&state.db)
            .await?
            .last_insert_id()
        };

        let _ = sqlx::query(
            "INSERT INTO easyconnect_external_identities (user_id, provider, provider_sub, email, name, avatar_url, linked_at, created_at, updated_at)
             VALUES (?, 'google', ?, ?, ?, ?, NOW(), NOW(), NOW())
             ON DUPLICATE KEY UPDATE email = VALUES(email), name = VALUES(name), avatar_url = VALUES(avatar_url), updated_at = NOW()",
        )
        .bind(uid)
        .bind(&profile.sub)
        .bind(profile.email.as_deref())
        .bind(profile.name.as_deref())
        .bind(profile.picture.as_deref())
        .execute(&state.db)
        .await;

        uid
    };

    let (cookie, resp) = create_session_and_cookie(&state, user_id, None, false).await?;
    record_audit(
        &state.db,
        Some(user_id),
        "GOOGLE_LOGIN_RUST",
        Some("User"),
        Some(user_id),
        json!({ "provider": "google" }),
        None,
        None,
    )
    .await;

    Ok((jar.add(cookie), Json(ApiResponse::ok(resp))))
}

#[derive(Debug, Deserialize)]
pub struct ExchangeQuery {
    pub token: String,
}

/// Centralized Custom Domain SSO token exchange (`tenant_auth_tokens`: SHA-256, single-use, 60s TTL).
pub async fn exchange_tenant_sso_token(
    State(state): State<AppState>,
    Query(query): Query<ExchangeQuery>,
) -> AppResult<Json<ApiResponse<Value>>> {
    if query.token.len() < 16 {
        return Err(AppError::Unauthenticated);
    }
    let token_hash = hex::encode(Sha256::digest(query.token.as_bytes()));

    let mut tx = state.db.begin().await?;

    #[derive(FromRow)]
    struct TokenRow {
        id: u64,
        user_id: u64,
    }

    let row = sqlx::query_as::<_, TokenRow>(
        "SELECT id, user_id FROM tenant_auth_tokens
         WHERE token_hash = ? AND used_at IS NULL AND expires_at > NOW()
         FOR UPDATE",
    )
    .bind(&token_hash)
    .fetch_optional(&mut *tx)
    .await?
    .ok_or(AppError::Unauthenticated)?;

    sqlx::query("UPDATE tenant_auth_tokens SET used_at = NOW() WHERE id = ?")
        .bind(row.id)
        .execute(&mut *tx)
        .await?;
    tx.commit().await?;

    let user_pub: String = sqlx::query_scalar("SELECT public_id FROM users WHERE id = ? LIMIT 1")
        .bind(row.user_id)
        .fetch_one(&state.db)
        .await?;

    Ok(Json(ApiResponse::ok(json!({
        "exchanged": true,
        "user_public_id": user_pub
    }))))
}

pub(crate) fn url_encode(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for b in s.bytes() {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                out.push(b as char);
            }
            _ => out.push_str(&format!("%{:02X}", b)),
        }
    }
    out
}

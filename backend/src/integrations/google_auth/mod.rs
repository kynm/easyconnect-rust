use crate::app::AppState;
use crate::error::{AppError, AppResult};
use crate::shared::ApiResponse;
use axum::extract::{Query, State};
use axum::routing::get;
use axum::{Json, Router};
use serde::{Deserialize, Serialize};
use serde_json::json;
use sha2::{Digest, Sha256};
use sqlx::FromRow;

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/api/v1/auth/google/url", get(google_login_url))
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

    let oauth_state = crate::shared::new_public_id();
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
pub struct ExchangeQuery {
    pub token: String,
}

/// Centralized Custom Domain SSO token exchange (`tenant_auth_tokens`: SHA-256, single-use, 60s TTL).
pub async fn exchange_tenant_sso_token(
    State(state): State<AppState>,
    Query(query): Query<ExchangeQuery>,
) -> AppResult<Json<ApiResponse<serde_json::Value>>> {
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

fn url_encode(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for b in s.bytes() {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                out.push(b as char);
            }
            _ => out.push_str(&format!("%{b:02X}")),
        }
    }
    out
}

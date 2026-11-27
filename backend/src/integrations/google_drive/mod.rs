use crate::app::AppState;
use crate::error::{AppError, AppResult};
use crate::integrations::google_auth::url_encode;
use crate::modules::auth::AuthContext;
use crate::security::audit::record_audit;
use crate::security::crypto::{decrypt_gcm, decrypt_token_compat, encrypt_gcm};
use crate::shared::ApiResponse;
use axum::extract::{Query, State};
use axum::http::{HeaderMap, HeaderValue, header};
use axum::response::{IntoResponse, Redirect, Response};
use axum::routing::{get, post};
use axum::{Json, Router};
use axum_extra::extract::cookie::{Cookie, CookieJar, SameSite};
use base64::{Engine, engine::general_purpose::URL_SAFE_NO_PAD};
use chrono::{Duration, Utc};
use rand::{RngCore, rngs::OsRng};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use sqlx::FromRow;
use utoipa::ToSchema;

pub(crate) mod objects;
mod sync;

const CALLBACK_PATH: &str = "/auth/google/drive/callback";
const DRIVE_STATE_COOKIE: &str = "ec_drive_oauth";
const STATE_LIFETIME_SECONDS: i64 = 600;

pub const DRIVE_MULTIPART_THRESHOLD_BYTES: usize = 5 * 1024 * 1024; // 5 MiB
pub const DRIVE_DEFAULT_CHUNK_BYTES: usize = 8 * 1024 * 1024; // 8 MiB
pub const DRIVE_MAX_CHUNK_BYTES: usize = 256 * 1024 * 1024; // 256 MiB
pub const DRIVE_CHUNK_ALIGNMENT: usize = 256 * 1024; // 256 KiB

pub fn router() -> Router<AppState> {
    Router::new()
        .merge(sync::router())
        .route("/api/v1/google-drive/status", get(drive_status))
        .route("/api/v1/google-drive/auth-url", get(drive_auth_url))
        .route("/api/v1/google-drive/callback", post(drive_callback))
        .route(CALLBACK_PATH, get(drive_browser_callback))
        .route("/api/v1/google-drive/disconnect", post(drive_disconnect))
}

#[derive(Debug, Serialize, ToSchema)]
pub struct DriveStatusDto {
    pub connected: bool,
    pub required: bool,
    pub status: String,
    pub email: Option<String>,
    pub name: Option<String>,
    pub root_folder_id: Option<String>,
    pub last_synced_at: Option<chrono::DateTime<chrono::Utc>>,
}

#[derive(Debug, FromRow)]
struct DriveConnRow {
    id: u64,
    email: Option<String>,
    name: Option<String>,
    status: String,
    root_easyconnect_folder_id: Option<String>,
    refresh_token_encrypted: Option<String>,
    last_synced_at: Option<chrono::DateTime<chrono::Utc>>,
}

/// Align resumable chunk size down to 256 KiB and clamp within [256 KiB, 256 MiB].
pub fn normalize_chunk_size(requested: usize) -> usize {
    let clamped = requested.clamp(DRIVE_CHUNK_ALIGNMENT, DRIVE_MAX_CHUNK_BYTES);
    (clamped / DRIVE_CHUNK_ALIGNMENT) * DRIVE_CHUNK_ALIGNMENT
}

/// Validate educational upload magic bytes and reject executables / PHP scripts / double extensions.
pub fn validate_upload_magic_bytes(
    filename: &str,
    bytes: &[u8],
) -> Result<&'static str, &'static str> {
    let lower = filename.to_ascii_lowercase();
    if lower.contains("..") || lower.contains('/') || lower.contains('\\') {
        return Err("UPLOAD_PATH_TRAVERSAL");
    }
    for forbidden in [
        ".php", ".phtml", ".exe", ".dll", ".bat", ".cmd", ".ps1", ".sh", ".svg",
    ] {
        if lower.ends_with(forbidden) {
            return Err("UPLOAD_FORBIDDEN_EXTENSION");
        }
    }
    if bytes.len() >= 2 && &bytes[..2] == b"MZ" {
        return Err("UPLOAD_EXECUTABLE_DETECTED");
    }
    if bytes.len() >= 4 && &bytes[..4] == b"\x7fELF" {
        return Err("UPLOAD_EXECUTABLE_DETECTED");
    }
    if bytes.len() >= 5 && &bytes[..5] == b"%PDF-" {
        return Ok("application/pdf");
    }
    if bytes.len() >= 8 && &bytes[..8] == b"\x89PNG\r\n\x1a\n" {
        return Ok("image/png");
    }
    if bytes.len() >= 3 && &bytes[..3] == b"\xff\xd8\xff" {
        return Ok("image/jpeg");
    }
    if bytes.len() >= 12 && &bytes[..4] == b"RIFF" && &bytes[8..12] == b"WEBP" {
        return Ok("image/webp");
    }
    if bytes.len() >= 4 && &bytes[..4] == b"PK\x03\x04" {
        return Ok("application/zip");
    }
    Ok("application/octet-stream")
}

#[utoipa::path(get, path = "/api/v1/google-drive/status", responses((status = 200, body = ApiResponse<DriveStatusDto>)))]
pub async fn drive_status(
    State(state): State<AppState>,
    auth: AuthContext,
) -> AppResult<Json<ApiResponse<DriveStatusDto>>> {
    let required = state.config.is_production() || state.config.google_drive_required_local;

    let conn = sqlx::query_as::<_, DriveConnRow>(
        "SELECT id, email, name, status, root_easyconnect_folder_id, refresh_token_encrypted, last_synced_at
         FROM user_google_connections
         WHERE user_id = ? AND provider = 'google_drive'
         ORDER BY id DESC LIMIT 1",
    )
    .bind(auth.user_id)
    .fetch_optional(&state.db)
    .await?;

    let Some(c) = conn else {
        return Ok(Json(ApiResponse::ok(DriveStatusDto {
            connected: false,
            required,
            status: "DISCONNECTED".to_string(),
            email: None,
            name: None,
            root_folder_id: None,
            last_synced_at: None,
        })));
    };

    // Transparently re-encrypt legacy Laravel Crypt refresh token into AES-256-GCM if both keys configured
    if let (Some(ref enc), Some(gcm_key)) = (
        c.refresh_token_encrypted,
        state.config.token_encryption_key.as_deref(),
    ) && let Ok((plain, true)) = decrypt_token_compat(
        enc,
        Some(gcm_key),
        state.config.legacy_laravel_app_key.as_deref(),
    ) && let Ok(reencrypted) = encrypt_gcm(&plain, gcm_key)
    {
        let _ = sqlx::query(
            "UPDATE user_google_connections SET refresh_token_encrypted = ?, updated_at = NOW()
             WHERE id = ? AND status = 'ACTIVE' AND BINARY refresh_token_encrypted = BINARY ?",
        )
        .bind(reencrypted)
        .bind(c.id)
        .bind(enc)
        .execute(&state.db)
        .await;
    }

    let is_active = c.status.eq_ignore_ascii_case("ACTIVE");
    Ok(Json(ApiResponse::ok(DriveStatusDto {
        connected: is_active,
        required,
        status: c.status,
        email: c.email,
        name: c.name,
        root_folder_id: c.root_easyconnect_folder_id,
        last_synced_at: c.last_synced_at,
    })))
}

pub async fn drive_auth_url(
    State(state): State<AppState>,
    auth: AuthContext,
    jar: CookieJar,
) -> AppResult<(CookieJar, HeaderMap, Json<ApiResponse<Value>>)> {
    auth.require_role("teacher")?;
    let (client_id, _, redirect_uri, key) = drive_credentials(&state)?;

    let mut nonce = [0u8; 32];
    OsRng.fill_bytes(&mut nonce);
    let nonce = URL_SAFE_NO_PAD.encode(nonce);
    let mut verifier = [0u8; 32];
    OsRng.fill_bytes(&mut verifier);
    let verifier = URL_SAFE_NO_PAD.encode(verifier);
    let challenge = URL_SAFE_NO_PAD.encode(Sha256::digest(verifier.as_bytes()));
    let session_id = auth.session_id.ok_or_else(invalid_state)?;
    let proof = encrypt_gcm(
        &serde_json::to_string(&DriveState {
            nonce: nonce.clone(),
            verifier,
            session_id,
            issued_at: Utc::now().timestamp(),
        })
        .map_err(|error| AppError::Internal(error.into()))?,
        key,
    )?;
    let url = format!(
        "https://accounts.google.com/o/oauth2/v2/auth?client_id={}&redirect_uri={}&response_type=code&scope={}&access_type=offline&prompt=consent&state={}&code_challenge={}&code_challenge_method=S256",
        url_encode(client_id),
        url_encode(redirect_uri),
        url_encode("https://www.googleapis.com/auth/drive.file openid email profile"),
        nonce,
        challenge,
    );
    let mut cookie = drive_cookie(proof, state.config.session_cookie_secure);
    cookie.set_max_age(time::Duration::seconds(STATE_LIFETIME_SECONDS));
    Ok((
        jar.add(cookie),
        private_response_headers(),
        Json(ApiResponse::ok(json!({
            "authorization_url": url,
            "state": nonce
        }))),
    ))
}

#[derive(Debug, Deserialize)]
pub struct DriveCallbackRequest {
    pub code: String,
    pub state: String,
}

#[derive(Deserialize)]
struct BrowserCallback {
    code: Option<String>,
    state: Option<String>,
    error: Option<String>,
}

#[derive(Serialize, Deserialize)]
struct DriveState {
    nonce: String,
    verifier: String,
    session_id: String,
    issued_at: i64,
}

fn drive_cookie(value: String, secure: bool) -> Cookie<'static> {
    Cookie::build((DRIVE_STATE_COOKIE, value))
        .path("/")
        .http_only(true)
        .same_site(SameSite::Lax)
        .secure(secure)
        .build()
}

fn private_response_headers() -> HeaderMap {
    HeaderMap::from_iter([
        (header::CACHE_CONTROL, HeaderValue::from_static("no-store")),
        (
            header::REFERRER_POLICY,
            HeaderValue::from_static("no-referrer"),
        ),
    ])
}

fn invalid_state() -> AppError {
    AppError::Unauthorized("Yêu cầu kết nối Drive đã hết hạn hoặc không khớp với phiên.".into())
}

fn drive_credentials(state: &AppState) -> AppResult<(&str, &str, &str, &str)> {
    let config = &state.config;
    match (
        config.google_drive_enabled,
        config.google_drive_teacher_client_id.as_deref(),
        config.google_drive_teacher_client_secret.as_deref(),
        config.google_drive_teacher_redirect_uri.as_deref(),
        config.token_encryption_key.as_deref(),
    ) {
        (true, Some(id), Some(secret), Some(redirect), Some(key))
            if reqwest::Url::parse(redirect).is_ok_and(|url| {
                url.path() == CALLBACK_PATH
                    && url.query().is_none()
                    && url.fragment().is_none()
                    && url.username().is_empty()
                    && url.password().is_none()
                    && (url.scheme() == "https"
                        || (!config.is_production()
                            && url.scheme() == "http"
                            && matches!(url.host_str(), Some("127.0.0.1" | "localhost"))))
            }) =>
        {
            Ok((id, secret, redirect, key))
        }
        _ => Err(AppError::ServiceUnavailable(
            "Kết nối Google Drive cá nhân chưa được cấu hình.".into(),
        )),
    }
}

fn state_verifier(
    payload: &DriveCallbackRequest,
    session_id: Option<&str>,
    encrypted: Option<&str>,
    key: &str,
) -> AppResult<String> {
    if payload.state.len() != 43 || payload.code.is_empty() || payload.code.len() > 2048 {
        return Err(invalid_state());
    }
    let decoded =
        decrypt_gcm(encrypted.ok_or_else(invalid_state)?, key).map_err(|_| invalid_state())?;
    let proof: DriveState = serde_json::from_str(&decoded).map_err(|_| invalid_state())?;
    let age = Utc::now().timestamp().saturating_sub(proof.issued_at);
    if Some(proof.session_id.as_str()) != session_id
        || proof.nonce != payload.state
        || !(0..=STATE_LIFETIME_SECONDS).contains(&age)
    {
        return Err(invalid_state());
    }
    Ok(proof.verifier)
}

#[derive(Debug, Deserialize)]
struct DriveTokenResp {
    access_token: String,
    refresh_token: Option<String>,
    expires_in: Option<i64>,
    token_type: Option<String>,
}

#[derive(Debug, Deserialize)]
struct GoogleProfileResp {
    sub: Option<String>,
    email: Option<String>,
    name: Option<String>,
    picture: Option<String>,
}

pub async fn drive_callback(
    State(state): State<AppState>,
    auth: AuthContext,
    jar: CookieJar,
    Json(payload): Json<DriveCallbackRequest>,
) -> Response {
    let result = finish_drive_connection(&state, &auth, &jar, payload).await;
    let jar = jar.remove(drive_cookie(
        String::new(),
        state.config.session_cookie_secure,
    ));
    (
        jar,
        private_response_headers(),
        result.map(|data| Json(ApiResponse::ok(data))),
    )
        .into_response()
}

async fn drive_browser_callback(
    State(state): State<AppState>,
    auth: Result<AuthContext, AppError>,
    jar: CookieJar,
    Query(query): Query<BrowserCallback>,
) -> impl IntoResponse {
    let status = match (auth, query.code, query.state, query.error) {
        (Ok(auth), Some(code), Some(oauth_state), None) => {
            let payload = DriveCallbackRequest {
                code,
                state: oauth_state,
            };
            match finish_drive_connection(&state, &auth, &jar, payload).await {
                Ok(_) => "connected",
                Err(_) => "failed",
            }
        }
        (_, _, _, Some(_)) => "declined",
        _ => "failed",
    };
    let jar = jar.remove(drive_cookie(
        String::new(),
        state.config.session_cookie_secure,
    ));
    (
        jar,
        private_response_headers(),
        Redirect::to(&format!("/teacher/connect-google-drive?drive={status}")),
    )
}

async fn finish_drive_connection(
    state: &AppState,
    auth: &AuthContext,
    jar: &CookieJar,
    payload: DriveCallbackRequest,
) -> AppResult<DriveStatusDto> {
    auth.require_role("teacher")?;
    let (client_id, client_secret, redirect_uri, gcm_key) = drive_credentials(state)?;
    let verifier = state_verifier(
        &payload,
        auth.session_id.as_deref(),
        jar.get(DRIVE_STATE_COOKIE).map(Cookie::value),
        gcm_key,
    )?;

    let http = reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(15))
        .build()
        .map_err(|e| AppError::Internal(anyhow::anyhow!("HTTP client error: {e}")))?;

    let tok_res = http
        .post("https://oauth2.googleapis.com/token")
        .form(&[
            ("code", payload.code.trim()),
            ("client_id", client_id),
            ("client_secret", client_secret),
            ("redirect_uri", redirect_uri),
            ("code_verifier", verifier.as_str()),
            ("grant_type", "authorization_code"),
        ])
        .send()
        .await
        .map_err(|_| AppError::BadGateway("Không thể kết nối Google Drive OAuth.".into()))?;

    if !tok_res.status().is_success() {
        return Err(AppError::Unauthorized(
            "Mã ủy quyền Google Drive không hợp lệ.".to_string(),
        ));
    }

    let tok: DriveTokenResp = tok_res
        .json()
        .await
        .map_err(|_| AppError::BadGateway("Phản hồi Google Drive token lỗi.".to_string()))?;

    let userinfo: GoogleProfileResp = http
        .get("https://openidconnect.googleapis.com/v1/userinfo")
        .bearer_auth(&tok.access_token)
        .send()
        .await
        .and_then(reqwest::Response::error_for_status)
        .map_err(|_| AppError::BadGateway("Không thể xác minh tài khoản Google Drive.".into()))?
        .json()
        .await
        .map_err(|_| AppError::BadGateway("Không thể đọc tài khoản Google Drive.".into()))?;
    let sub = userinfo
        .sub
        .filter(|id| !id.is_empty())
        .ok_or_else(|| AppError::BadGateway("Google Drive không cung cấp mã tài khoản.".into()))?;
    let existing = sqlx::query_as::<_, (Option<String>, Option<String>, Option<chrono::DateTime<Utc>>)>(
        "SELECT root_easyconnect_folder_id, refresh_token_encrypted, last_synced_at
         FROM user_google_connections WHERE user_id = ? AND provider = 'google_drive' AND google_account_id = ? ORDER BY id DESC LIMIT 1",
    ).bind(auth.user_id).bind(&sub).fetch_optional(&state.db).await?;
    let (existing_folder, previous_refresh, last_synced_at) = existing.unwrap_or_default();

    let access_enc = encrypt_gcm(&tok.access_token, gcm_key)?;
    let refresh_enc = match tok.refresh_token {
        Some(ref rt) => encrypt_gcm(rt, gcm_key)?,
        None => previous_refresh.ok_or_else(|| AppError::Conflict("Google chưa cấp quyền truy cập ngoại tuyến. Hãy kết nối lại và chấp thuận quyền Drive.".into()))?,
    };
    let mut created_folder = false;
    let root_folder_id = if let Some(id) = existing_folder {
        id
    } else {
        let folder: Value = http
            .post("https://www.googleapis.com/drive/v3/files")
            .query(&[("fields", "id")])
            .bearer_auth(&tok.access_token)
            .json(&json!({"name":"EasyConnect","mimeType":"application/vnd.google-apps.folder"}))
            .send()
            .await
            .and_then(reqwest::Response::error_for_status)
            .map_err(|_| {
                AppError::BadGateway("Không thể tạo thư mục EasyConnect trên Drive.".into())
            })?
            .json()
            .await
            .map_err(|_| AppError::BadGateway("Không thể đọc thư mục mới trên Drive.".into()))?;
        created_folder = true;
        folder["id"]
            .as_str()
            .filter(|id| {
                !id.is_empty()
                    && id
                        .bytes()
                        .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_'))
            })
            .ok_or_else(|| AppError::BadGateway("Mã thư mục Google Drive không hợp lệ.".into()))?
            .to_owned()
    };
    let expires_at =
        Utc::now() + Duration::seconds(tok.expires_in.unwrap_or(3600).clamp(1, 86_400));
    let token_type = tok.token_type.unwrap_or_else(|| "Bearer".to_string());
    let GoogleProfileResp {
        email,
        name,
        picture: avatar,
        ..
    } = userinfo;

    let saved = sqlx::query(
        "INSERT INTO user_google_connections
         (user_id, provider, google_account_id, email, name, avatar_url, access_token_encrypted, refresh_token_encrypted, token_type, expires_at, scopes, root_easyconnect_folder_id, last_synced_at, status, created_at, updated_at)
         VALUES (?, 'google_drive', ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, 'ACTIVE', NOW(), NOW())
         ON DUPLICATE KEY UPDATE
           google_account_id = VALUES(google_account_id),
           email = VALUES(email), name = VALUES(name), avatar_url = VALUES(avatar_url),
           access_token_encrypted = VALUES(access_token_encrypted),
           refresh_token_encrypted = VALUES(refresh_token_encrypted),
           expires_at = VALUES(expires_at),
           root_easyconnect_folder_id = VALUES(root_easyconnect_folder_id),
           last_synced_at = VALUES(last_synced_at), status = 'ACTIVE', revoked_at = NULL, updated_at = NOW()",
    )
    .bind(auth.user_id)
    .bind(&sub)
    .bind(email.as_deref())
    .bind(name.as_deref())
    .bind(avatar.as_deref())
    .bind(&access_enc)
    .bind(&refresh_enc)
    .bind(&token_type)
    .bind(expires_at)
    .bind(sqlx::types::Json(json!(["drive.file"])))
    .bind(&root_folder_id)
    .bind(last_synced_at)
    .execute(&state.db)
    .await;
    if let Err(error) = saved {
        if created_folder {
            let _ = http
                .delete(format!(
                    "https://www.googleapis.com/drive/v3/files/{root_folder_id}"
                ))
                .bearer_auth(&tok.access_token)
                .send()
                .await;
        }
        return Err(error.into());
    }

    record_audit(
        &state.db,
        Some(auth.user_id),
        "GOOGLE_DRIVE_CONNECTED_RUST",
        Some("UserGoogleConnection"),
        Some(auth.user_id),
        json!({ "provider": "google_drive" }),
        None,
        None,
    )
    .await;

    Ok(DriveStatusDto {
        connected: true,
        required: state.config.is_production() || state.config.google_drive_required_local,
        status: "ACTIVE".to_string(),
        email,
        name,
        root_folder_id: Some(root_folder_id),
        last_synced_at,
    })
}

#[utoipa::path(post, path = "/api/v1/google-drive/disconnect", responses((status = 200)))]
pub async fn drive_disconnect(
    State(state): State<AppState>,
    auth: AuthContext,
) -> AppResult<Json<ApiResponse<serde_json::Value>>> {
    auth.require_role("teacher")?;
    let mut tx = state.db.begin().await?;
    let encrypted = sqlx::query_scalar::<_, Option<String>>(
        "SELECT COALESCE(refresh_token_encrypted, access_token_encrypted) FROM user_google_connections
         WHERE user_id = ? AND provider = 'google_drive' AND status = 'ACTIVE' FOR UPDATE",
    ).bind(auth.user_id).fetch_optional(&mut *tx).await?.flatten();
    sqlx::query(
        "UPDATE user_google_connections
         SET status = 'DISCONNECTED', access_token_encrypted = NULL, refresh_token_encrypted = NULL,
             revoked_at = NOW(), updated_at = NOW()
         WHERE user_id = ? AND provider = 'google_drive' AND status = 'ACTIVE'",
    )
    .bind(auth.user_id)
    .execute(&mut *tx)
    .await?;
    tx.commit().await?;

    let mut remote_revoked = false;
    if let Some(encrypted) = encrypted
        && let Ok((token, _)) = decrypt_token_compat(
            &encrypted,
            state.config.token_encryption_key.as_deref(),
            state.config.legacy_laravel_app_key.as_deref(),
        )
        && let Ok(http) = reqwest::Client::builder()
            .timeout(std::time::Duration::from_secs(8))
            .build()
    {
        remote_revoked = http
            .post("https://oauth2.googleapis.com/revoke")
            .form(&[("token", token.as_str())])
            .send()
            .await
            .is_ok_and(|response| response.status().is_success());
    }

    record_audit(
        &state.db,
        Some(auth.user_id),
        "GOOGLE_DRIVE_DISCONNECTED_RUST",
        Some("UserGoogleConnection"),
        Some(auth.user_id),
        json!({ "provider": "google_drive", "remote_revoked": remote_revoked }),
        None,
        None,
    )
    .await;

    Ok(Json(ApiResponse::ok(
        json!({ "disconnected": true, "remote_revoked": remote_revoked }),
    )))
}

/// Parse HTTP `Range: bytes=START-END` header for `206 Partial Content` streaming (EC-MEDIA-001).
pub fn parse_http_range(header_val: &str, total_size: u64) -> Option<(u64, u64)> {
    if total_size == 0 {
        return None;
    }
    let spec = header_val.trim().strip_prefix("bytes=")?;
    let (start_s, end_s) = spec.split_once('-')?;
    let start: u64 = start_s.parse().ok()?;
    if start >= total_size {
        return None;
    }
    let end: u64 = if end_s.is_empty() {
        total_size - 1
    } else {
        end_s.parse::<u64>().ok()?.min(total_size - 1)
    };
    if end < start {
        return None;
    }
    Some((start, end))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn drive_oauth_proof_requires_same_session_state_and_fresh_timestamp() -> anyhow::Result<()> {
        let key = base64::engine::general_purpose::STANDARD.encode([17u8; 32]);
        let mut proof = DriveState {
            nonce: URL_SAFE_NO_PAD.encode([19u8; 32]),
            verifier: URL_SAFE_NO_PAD.encode([23u8; 32]),
            session_id: "staging-session".into(),
            issued_at: Utc::now().timestamp(),
        };
        let request = DriveCallbackRequest {
            code: "example".into(),
            state: proof.nonce.clone(),
        };
        let cookie = encrypt_gcm(&serde_json::to_string(&proof)?, &key)?;
        assert_eq!(
            state_verifier(&request, Some("staging-session"), Some(&cookie), &key)?,
            proof.verifier
        );
        assert!(state_verifier(&request, Some("another-session"), Some(&cookie), &key).is_err());
        assert!(state_verifier(&request, Some("staging-session"), None, &key).is_err());
        proof.issued_at -= STATE_LIFETIME_SECONDS + 2;
        let stale = encrypt_gcm(&serde_json::to_string(&proof)?, &key)?;
        assert!(state_verifier(&request, Some("staging-session"), Some(&stale), &key).is_err());
        Ok(())
    }

    #[test]
    fn http_range_parsing() {
        assert_eq!(parse_http_range("bytes=0-1023", 4096), Some((0, 1023)));
        assert_eq!(parse_http_range("bytes=100-", 500), Some((100, 499)));
        assert_eq!(parse_http_range("bytes=500-600", 500), None);
        assert_eq!(parse_http_range("bytes=200-100", 500), None);
    }

    #[test]
    fn chunk_alignment_and_clamping() {
        assert_eq!(normalize_chunk_size(100), DRIVE_CHUNK_ALIGNMENT);
        assert_eq!(
            normalize_chunk_size(DRIVE_DEFAULT_CHUNK_BYTES),
            8 * 1024 * 1024
        );
        assert_eq!(
            normalize_chunk_size(500 * 1024 * 1024),
            DRIVE_MAX_CHUNK_BYTES
        );
        assert_eq!(normalize_chunk_size(300 * 1024), 256 * 1024);
    }

    #[test]
    fn upload_magic_byte_guard() {
        assert_eq!(
            validate_upload_magic_bytes("bai_tap.pdf", b"%PDF-1.7\n"),
            Ok("application/pdf")
        );
        assert_eq!(
            validate_upload_magic_bytes("shell.php", b"<?php echo 1;"),
            Err("UPLOAD_FORBIDDEN_EXTENSION")
        );
        assert_eq!(
            validate_upload_magic_bytes("avatar.svg", b"<svg></svg>"),
            Err("UPLOAD_FORBIDDEN_EXTENSION")
        );
        assert_eq!(
            validate_upload_magic_bytes("evil.pdf", b"MZ\x90\x00"),
            Err("UPLOAD_EXECUTABLE_DETECTED")
        );
        assert_eq!(
            validate_upload_magic_bytes("../etc/passwd", b"abc"),
            Err("UPLOAD_PATH_TRAVERSAL")
        );
    }
}

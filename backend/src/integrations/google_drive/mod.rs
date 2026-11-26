use crate::app::AppState;
use crate::error::{AppError, AppResult};
use crate::integrations::google_auth::url_encode;
use crate::modules::auth::AuthContext;
use crate::security::audit::record_audit;
use crate::security::crypto::{decrypt_token_compat, encrypt_gcm};
use crate::shared::{ApiResponse, new_public_id};
use axum::extract::State;
use axum::routing::{get, post};
use axum::{Json, Router};
use chrono::{Duration, Utc};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sqlx::FromRow;
use utoipa::ToSchema;

pub const DRIVE_MULTIPART_THRESHOLD_BYTES: usize = 5 * 1024 * 1024; // 5 MiB
pub const DRIVE_DEFAULT_CHUNK_BYTES: usize = 8 * 1024 * 1024; // 8 MiB
pub const DRIVE_MAX_CHUNK_BYTES: usize = 256 * 1024 * 1024; // 256 MiB
pub const DRIVE_CHUNK_ALIGNMENT: usize = 256 * 1024; // 256 KiB

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/api/v1/google-drive/status", get(drive_status))
        .route("/api/v1/google-drive/auth-url", get(drive_auth_url))
        .route("/api/v1/google-drive/callback", post(drive_callback))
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
            "UPDATE user_google_connections SET refresh_token_encrypted = ?, updated_at = NOW() WHERE id = ?",
        )
        .bind(reencrypted)
        .bind(c.id)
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
) -> AppResult<Json<ApiResponse<Value>>> {
    auth.require_role("teacher")?;
    let client_id = state.config.google_client_id.as_deref().ok_or_else(|| {
        AppError::ServiceUnavailable("GOOGLE_CLIENT_ID chưa được cấu hình.".to_string())
    })?;
    let redirect_uri = state.config.google_redirect_uri.as_deref().ok_or_else(|| {
        AppError::ServiceUnavailable("GOOGLE_REDIRECT_URI chưa được cấu hình.".to_string())
    })?;

    let oauth_state = format!("drive_{}", new_public_id());
    let url = format!(
        "https://accounts.google.com/o/oauth2/v2/auth?client_id={}&redirect_uri={}&response_type=code&scope={}&access_type=offline&prompt=consent&state={}",
        url_encode(client_id),
        url_encode(redirect_uri),
        url_encode("https://www.googleapis.com/auth/drive.file openid email profile"),
        url_encode(&oauth_state),
    );
    Ok(Json(ApiResponse::ok(json!({
        "authorization_url": url,
        "state": oauth_state
    }))))
}

#[derive(Debug, Deserialize)]
pub struct DriveCallbackRequest {
    pub code: String,
    pub redirect_uri: Option<String>,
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
    Json(payload): Json<DriveCallbackRequest>,
) -> AppResult<Json<ApiResponse<DriveStatusDto>>> {
    auth.require_role("teacher")?;
    let client_id = state.config.google_client_id.as_deref().ok_or_else(|| {
        AppError::ServiceUnavailable("GOOGLE_CLIENT_ID chưa được cấu hình.".to_string())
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
    let gcm_key = state
        .config
        .token_encryption_key
        .as_deref()
        .ok_or_else(|| {
            AppError::ServiceUnavailable(
                "TOKEN_ENCRYPTION_KEY chưa được cấu hình để mã hóa token Drive.".to_string(),
            )
        })?;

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
            ("grant_type", "authorization_code"),
        ])
        .send()
        .await
        .map_err(|e| AppError::BadGateway(format!("Không thể kết nối Google Drive OAuth: {e}")))?;

    if !tok_res.status().is_success() {
        return Err(AppError::Unauthorized(
            "Mã ủy quyền Google Drive không hợp lệ.".to_string(),
        ));
    }

    let tok: DriveTokenResp = tok_res
        .json()
        .await
        .map_err(|_| AppError::BadGateway("Phản hồi Google Drive token lỗi.".to_string()))?;

    let userinfo: Option<GoogleProfileResp> = match http
        .get("https://openidconnect.googleapis.com/v1/userinfo")
        .bearer_auth(&tok.access_token)
        .send()
        .await
    {
        Ok(r) if r.status().is_success() => r.json().await.ok(),
        _ => None,
    };

    // Create dedicated `EasyConnect` root folder on teacher's Google Drive (`drive.file` scope)
    let root_folder_id: Option<String> = match http
        .post("https://www.googleapis.com/drive/v3/files")
        .bearer_auth(&tok.access_token)
        .json(&json!({
            "name": "EasyConnect",
            "mimeType": "application/vnd.google-apps.folder"
        }))
        .send()
        .await
    {
        Ok(r) if r.status().is_success() => r
            .json::<Value>()
            .await
            .ok()
            .and_then(|v| v.get("id").and_then(|x| x.as_str()).map(String::from)),
        _ => None,
    };

    let access_enc = encrypt_gcm(&tok.access_token, gcm_key)?;
    let refresh_enc = match tok.refresh_token {
        Some(ref rt) => Some(encrypt_gcm(rt, gcm_key)?),
        None => None,
    };
    let expires_at = Utc::now() + Duration::seconds(tok.expires_in.unwrap_or(3600));
    let token_type = tok.token_type.unwrap_or_else(|| "Bearer".to_string());
    let email = userinfo.as_ref().and_then(|u| u.email.clone());
    let name = userinfo.as_ref().and_then(|u| u.name.clone());
    let avatar = userinfo.as_ref().and_then(|u| u.picture.clone());
    let sub = userinfo.as_ref().and_then(|u| u.sub.clone());

    sqlx::query(
        "INSERT INTO user_google_connections
         (user_id, provider, google_account_id, email, name, avatar_url, access_token_encrypted, refresh_token_encrypted, token_type, expires_at, scopes, root_easyconnect_folder_id, last_synced_at, status, created_at, updated_at)
         VALUES (?, 'google_drive', ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, NOW(), 'ACTIVE', NOW(), NOW())
         ON DUPLICATE KEY UPDATE
           google_account_id = VALUES(google_account_id),
           email = VALUES(email), name = VALUES(name), avatar_url = VALUES(avatar_url),
           access_token_encrypted = VALUES(access_token_encrypted),
           refresh_token_encrypted = COALESCE(VALUES(refresh_token_encrypted), refresh_token_encrypted),
           expires_at = VALUES(expires_at),
           root_easyconnect_folder_id = COALESCE(VALUES(root_easyconnect_folder_id), root_easyconnect_folder_id),
           last_synced_at = NOW(), status = 'ACTIVE', revoked_at = NULL, updated_at = NOW()",
    )
    .bind(auth.user_id)
    .bind(sub.as_deref())
    .bind(email.as_deref())
    .bind(name.as_deref())
    .bind(avatar.as_deref())
    .bind(&access_enc)
    .bind(refresh_enc.as_deref())
    .bind(&token_type)
    .bind(expires_at)
    .bind(sqlx::types::Json(json!(["drive.file"])))
    .bind(root_folder_id.as_deref())
    .execute(&state.db)
    .await?;

    record_audit(
        &state.db,
        Some(auth.user_id),
        "GOOGLE_DRIVE_CONNECTED_RUST",
        Some("UserGoogleConnection"),
        Some(auth.user_id),
        json!({ "email": email, "root_folder_id": root_folder_id }),
        None,
        None,
    )
    .await;

    Ok(Json(ApiResponse::ok(DriveStatusDto {
        connected: true,
        required: state.config.is_production() || state.config.google_drive_required_local,
        status: "ACTIVE".to_string(),
        email,
        name,
        root_folder_id,
        last_synced_at: Some(Utc::now()),
    })))
}

#[utoipa::path(post, path = "/api/v1/google-drive/disconnect", responses((status = 200)))]
pub async fn drive_disconnect(
    State(state): State<AppState>,
    auth: AuthContext,
) -> AppResult<Json<ApiResponse<serde_json::Value>>> {
    // EC-STORAGE-005: Disconnect stops new personal uploads without deleting historical personal Drive files
    sqlx::query(
        "UPDATE user_google_connections
         SET status = 'DISCONNECTED', access_token_encrypted = NULL, refresh_token_encrypted = NULL,
             revoked_at = NOW(), updated_at = NOW()
         WHERE user_id = ? AND provider = 'google_drive' AND status = 'ACTIVE'",
    )
    .bind(auth.user_id)
    .execute(&state.db)
    .await?;

    record_audit(
        &state.db,
        Some(auth.user_id),
        "GOOGLE_DRIVE_DISCONNECTED_RUST",
        Some("UserGoogleConnection"),
        Some(auth.user_id),
        json!({ "provider": "google_drive" }),
        None,
        None,
    )
    .await;

    Ok(Json(ApiResponse::ok(json!({ "disconnected": true }))))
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

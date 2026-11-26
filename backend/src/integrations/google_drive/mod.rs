use crate::app::AppState;
use crate::error::AppResult;
use crate::modules::auth::AuthContext;
use crate::security::audit::record_audit;
use crate::security::crypto::{decrypt_token_compat, encrypt_gcm};
use crate::shared::ApiResponse;
use axum::extract::State;
use axum::routing::{get, post};
use axum::{Json, Router};
use serde::Serialize;
use serde_json::json;
use sqlx::FromRow;
use utoipa::ToSchema;

pub const DRIVE_MULTIPART_THRESHOLD_BYTES: usize = 5 * 1024 * 1024; // 5 MiB
pub const DRIVE_DEFAULT_CHUNK_BYTES: usize = 8 * 1024 * 1024; // 8 MiB
pub const DRIVE_MAX_CHUNK_BYTES: usize = 256 * 1024 * 1024; // 256 MiB
pub const DRIVE_CHUNK_ALIGNMENT: usize = 256 * 1024; // 256 KiB

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/api/v1/google-drive/status", get(drive_status))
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

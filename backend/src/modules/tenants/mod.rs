use crate::app::AppState;
use crate::error::{AppError, AppResult};
use crate::modules::auth::AuthContext;
use crate::shared::{ApiResponse, is_valid_public_id, new_public_id};
use axum::extract::{Path, State};
use axum::http::header::HOST;
use axum::http::{HeaderMap, HeaderValue};
use axum::response::IntoResponse;
use axum::routing::{delete, get, post};
use axum::{Json, Router};
use hickory_resolver::TokioResolver;
use hickory_resolver::proto::rr::rdata::TXT;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sqlx::FromRow;
use std::time::Duration;

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/manifest.webmanifest", get(manifest))
        .route("/api/v1/domains", get(list_domains).post(add_domain))
        .route("/api/v1/domains/{public_id}/verify", post(verify_domain))
        .route("/api/v1/domains/{public_id}", delete(delete_domain))
}

#[derive(Debug, FromRow)]
struct TenantBrandRow {
    name: String,
    brand_settings: Option<sqlx::types::Json<serde_json::Value>>,
}

/// Dynamic Web App Manifest supporting both EasyConnect default brand and active custom domains.
pub async fn manifest(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> AppResult<impl IntoResponse> {
    let host = headers
        .get(HOST)
        .and_then(|v| v.to_str().ok())
        .unwrap_or("connect.easycheck.io.vn")
        .split(':')
        .next()
        .unwrap_or("connect.easycheck.io.vn")
        .to_ascii_lowercase();

    let (app_name, short_name, theme_color) = if state.config.is_system_domain(&host) {
        (
            "EasyConnect — Nền tảng học tập & kiểm tra trực tuyến".to_string(),
            "EasyConnect".to_string(),
            "#2563EB".to_string(),
        )
    } else {
        let tenant = sqlx::query_as::<_, TenantBrandRow>(
            "SELECT t.name, t.brand_settings
             FROM tenant_domains td
             JOIN tenants t ON t.id = td.tenant_id
             WHERE LOWER(td.hostname) = ? AND td.connection_status = 'ACTIVE' AND t.status = 'ACTIVE'
               AND td.verification_status = 'VERIFIED' AND td.ssl_status = 'ACTIVE'
             LIMIT 1",
        )
        .bind(&host)
        .fetch_optional(&state.db)
        .await?;

        if let Some(t) = tenant {
            let color = t
                .brand_settings
                .as_ref()
                .and_then(|j| j.0.get("primary_color"))
                .and_then(|v| v.as_str())
                .unwrap_or("#2563EB")
                .to_string();
            (t.name.clone(), t.name, color)
        } else {
            (
                "EasyConnect".to_string(),
                "EasyConnect".to_string(),
                "#2563EB".to_string(),
            )
        }
    };

    let body = json!({
        "name": app_name,
        "short_name": short_name,
        "id": "/",
        "start_url": "/app",
        "display": "standalone",
        "background_color": "#ffffff",
        "theme_color": theme_color,
        "icons": [
            { "src": "/icons/icon-192.png", "sizes": "192x192", "type": "image/png" },
            { "src": "/icons/icon-512.png", "sizes": "512x512", "type": "image/png" },
            { "src": "/icons/icon-maskable-192.png", "sizes": "192x192", "type": "image/png", "purpose": "maskable" },
            { "src": "/icons/icon-maskable-512.png", "sizes": "512x512", "type": "image/png", "purpose": "maskable" }
        ]
    });

    Ok((
        [(
            axum::http::header::CONTENT_TYPE,
            HeaderValue::from_static("application/manifest+json; charset=utf-8"),
        )],
        Json(body),
    ))
}

#[derive(Debug, Serialize, FromRow)]
pub struct TenantDomainDto {
    pub public_id: String,
    pub hostname: String,
    pub is_primary: i8,
    pub verification_status: String,
    pub ssl_status: String,
    pub connection_status: String,
    pub cname_target: Option<String>,
    pub ownership_verification_name: Option<String>,
    pub ownership_verification_value: Option<String>,
    pub last_checked_at: Option<chrono::DateTime<chrono::Utc>>,
}

async fn resolve_owned_tenant(state: &AppState, auth: &AuthContext) -> AppResult<(u64, u32)> {
    #[derive(FromRow)]
    struct TRow {
        id: u64,
        max_custom_domains: u32,
    }
    let existing = sqlx::query_as::<_, TRow>(
        "SELECT id, max_custom_domains FROM tenants
         WHERE owner_id = ? AND workspace_id = ? AND status = 'ACTIVE' LIMIT 1",
    )
    .bind(auth.user_id)
    .bind(auth.active_workspace_id)
    .fetch_optional(&state.db)
    .await?;

    if let Some(t) = existing {
        return Ok((t.id, t.max_custom_domains));
    }
    Err(AppError::NotFound(
        "Tài khoản chưa kích hoạt Trung tâm / Tenant tên miền riêng.".to_string(),
    ))
}

pub async fn list_domains(
    State(state): State<AppState>,
    auth: AuthContext,
) -> AppResult<Json<ApiResponse<Value>>> {
    auth.require_role("teacher")?;
    let tenant = sqlx::query_as::<_, TenantBrandRow>(
        "SELECT name, brand_settings FROM tenants
         WHERE owner_id = ? AND workspace_id = ? AND status = 'ACTIVE' LIMIT 1",
    )
    .bind(auth.user_id)
    .bind(auth.active_workspace_id)
    .fetch_optional(&state.db)
    .await?;

    let domains = sqlx::query_as::<_, TenantDomainDto>(
        "SELECT td.public_id, td.hostname, td.is_primary, td.verification_status, td.ssl_status,
                td.connection_status, td.cname_target, td.ownership_verification_name,
                td.ownership_verification_value, td.last_checked_at
         FROM tenant_domains td
         JOIN tenants t ON t.id = td.tenant_id
         WHERE t.owner_id = ? AND t.workspace_id = ? AND t.status = 'ACTIVE'
         ORDER BY td.is_primary DESC, td.id DESC",
    )
    .bind(auth.user_id)
    .bind(auth.active_workspace_id)
    .fetch_all(&state.db)
    .await?;

    Ok(Json(ApiResponse::ok(json!({
        "tenant": tenant.map(|t| json!({ "name": t.name, "brand_settings": t.brand_settings.map(|j| j.0) })),
        "domains": domains
    }))))
}

#[derive(Debug, Deserialize)]
pub struct AddDomainRequest {
    pub hostname: String,
    pub is_primary: Option<bool>,
}

pub async fn add_domain(
    State(state): State<AppState>,
    auth: AuthContext,
    Json(payload): Json<AddDomainRequest>,
) -> AppResult<Json<ApiResponse<TenantDomainDto>>> {
    auth.require_role("teacher")?;
    let host = payload.hostname.trim().to_ascii_lowercase();
    if host.len() < 4
        || host.len() > 190
        || !host.contains('.')
        || host.parse::<std::net::IpAddr>().is_ok()
        || host.split('.').any(|label| {
            label.is_empty()
                || label.len() > 63
                || label.starts_with('-')
                || label.ends_with('-')
                || !label
                    .bytes()
                    .all(|byte| byte.is_ascii_alphanumeric() || byte == b'-')
        })
    {
        return Err(AppError::Validation("Tên miền không hợp lệ.".to_string()));
    }
    if state.config.is_system_domain(&host) {
        return Err(AppError::Validation(
            "Không thể sử dụng tên miền hệ thống.".to_string(),
        ));
    }

    let (tenant_id, max_domains) = resolve_owned_tenant(&state, &auth).await?;
    let current_count: i64 =
        sqlx::query_scalar("SELECT COUNT(*) FROM tenant_domains WHERE tenant_id = ?")
            .bind(tenant_id)
            .fetch_one(&state.db)
            .await?;
    if (current_count as u32) >= max_domains.max(1) {
        return Err(AppError::Forbidden(format!(
            "Đã đạt giới hạn {} tên miền cho trung tâm.",
            max_domains.max(1)
        )));
    }

    let pub_id = new_public_id();
    let txt_name = format!("_easyconnect-verify.{host}");
    let txt_val = format!("ec-verify={pub_id}");
    let cname = "connect.easycheck.io.vn".to_string();
    let is_primary = i8::from(payload.is_primary.unwrap_or(current_count == 0));

    sqlx::query(
        "INSERT INTO tenant_domains
         (public_id, tenant_id, hostname, is_primary, is_apex, verification_status, ssl_status, connection_status,
          ownership_verification_type, ownership_verification_name, ownership_verification_value, cname_target, created_at, updated_at)
         VALUES (?, ?, ?, ?, 0, 'PENDING_DNS', 'PENDING', 'PENDING', 'TXT', ?, ?, ?, NOW(), NOW())",
    )
    .bind(&pub_id)
    .bind(tenant_id)
    .bind(&host)
    .bind(is_primary)
    .bind(&txt_name)
    .bind(&txt_val)
    .bind(&cname)
    .execute(&state.db)
    .await?;

    let log_pub = new_public_id();
    let _ = sqlx::query(
        "INSERT INTO tenant_domain_logs (public_id, tenant_id, action, operator_id, details, created_at, updated_at)
         VALUES (?, ?, 'DOMAIN_ADDED', ?, ?, NOW(), NOW())",
    )
    .bind(&log_pub)
    .bind(tenant_id)
    .bind(auth.user_id)
    .bind(sqlx::types::Json(json!({ "hostname": host })))
    .execute(&state.db)
    .await;

    Ok(Json(ApiResponse::ok(TenantDomainDto {
        public_id: pub_id,
        hostname: host,
        is_primary,
        verification_status: "PENDING_DNS".to_string(),
        ssl_status: "PENDING".to_string(),
        connection_status: "PENDING".to_string(),
        cname_target: Some(cname),
        ownership_verification_name: Some(txt_name),
        ownership_verification_value: Some(txt_val),
        last_checked_at: None,
    })))
}

pub async fn verify_domain(
    State(state): State<AppState>,
    auth: AuthContext,
    Path(public_id): Path<String>,
) -> AppResult<Json<ApiResponse<Value>>> {
    auth.require_role("teacher")?;
    if !is_valid_public_id(&public_id) {
        return Err(AppError::NotFound("Không tìm thấy tên miền.".to_string()));
    }
    let (tenant_id, _) = resolve_owned_tenant(&state, &auth).await?;
    let (host, challenge_name, challenge_value): (String, Option<String>, Option<String>) =
        sqlx::query_as(
            "SELECT hostname, ownership_verification_name, ownership_verification_value
         FROM tenant_domains WHERE public_id = ? AND tenant_id = ? LIMIT 1",
        )
        .bind(&public_id)
        .bind(tenant_id)
        .fetch_optional(&state.db)
        .await?
        .ok_or_else(|| AppError::NotFound("Không tìm thấy tên miền.".to_string()))?;
    let (Some(name), Some(value)) = (
        challenge_name.filter(|name| !name.is_empty()),
        challenge_value.filter(|value| !value.is_empty()),
    ) else {
        return Err(AppError::Conflict(
            "Tên miền chưa có bản ghi TXT để xác minh.".into(),
        ));
    };
    let resolved = verify_txt(&name, &value).await?;
    let verification_status = if resolved { "VERIFIED" } else { "PENDING_DNS" };

    sqlx::query(
        "UPDATE tenant_domains
         SET verification_status = ?, last_checked_at = NOW(),
             verified_at = IF(? = 'VERIFIED', COALESCE(verified_at, NOW()), NULL), updated_at = NOW()
         WHERE public_id = ? AND tenant_id = ? AND ownership_verification_name = ?
           AND ownership_verification_value = ?",
    )
    .bind(verification_status)
    .bind(verification_status)
    .bind(&public_id)
    .bind(tenant_id)
    .bind(&name)
    .bind(&value)
    .execute(&state.db)
    .await?;
    let connection_status: String = sqlx::query_scalar(
        "SELECT connection_status FROM tenant_domains WHERE public_id = ? AND tenant_id = ?
           AND ownership_verification_name = ? AND ownership_verification_value = ?",
    )
    .bind(&public_id)
    .bind(tenant_id)
    .bind(name)
    .bind(value)
    .fetch_optional(&state.db)
    .await?
    .ok_or_else(|| {
        AppError::Conflict("Cấu hình tên miền đã thay đổi. Vui lòng kiểm tra lại.".into())
    })?;

    Ok(Json(ApiResponse::ok(json!({
        "hostname": host,
        "dns_resolved": resolved,
        "txt_matched": resolved,
        "verification_status": verification_status,
        "connection_status": connection_status
    }))))
}

async fn verify_txt(name: &str, expected: &str) -> AppResult<bool> {
    let unavailable =
        || AppError::ServiceUnavailable("Chưa thể kiểm tra DNS. Vui lòng thử lại.".into());
    let resolver = TokioResolver::builder_tokio()
        .map_err(|_| unavailable())?
        .build();
    let name = format!("{}.", name.trim_end_matches('.'));
    let lookup = tokio::time::timeout(Duration::from_secs(6), resolver.txt_lookup(name))
        .await
        .map_err(|_| unavailable())?;
    match lookup {
        Ok(result) => Ok(result
            .iter()
            .any(|record| matches_challenge(record, expected))),
        Err(error) if error.is_no_records_found() => Ok(false),
        Err(_) => Err(unavailable()),
    }
}

fn matches_challenge(record: &TXT, expected: &str) -> bool {
    record
        .txt_data()
        .iter()
        .flat_map(|part| part.iter().copied())
        .eq(expected.bytes())
}

pub async fn delete_domain(
    State(state): State<AppState>,
    auth: AuthContext,
    Path(public_id): Path<String>,
) -> AppResult<Json<ApiResponse<Value>>> {
    auth.require_role("teacher")?;
    if !is_valid_public_id(&public_id) {
        return Err(AppError::NotFound("Không tìm thấy tên miền.".to_string()));
    }
    let (tenant_id, _) = resolve_owned_tenant(&state, &auth).await?;
    let affected = sqlx::query("DELETE FROM tenant_domains WHERE public_id = ? AND tenant_id = ?")
        .bind(&public_id)
        .bind(tenant_id)
        .execute(&state.db)
        .await?
        .rows_affected();

    if affected == 0 {
        return Err(AppError::NotFound("Không tìm thấy tên miền.".to_string()));
    }
    Ok(Json(ApiResponse::ok(json!({ "deleted": true }))))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ownership_challenge_requires_exact_txt_record() {
        let record = TXT::from_bytes(vec![b"ec-verify=", b"test-challenge"]);
        assert!(matches_challenge(&record, "ec-verify=test-challenge"));
        assert!(!matches_challenge(&record, "ec-verify=test"));
        assert!(!matches_challenge(&record, "test-challenge"));
    }
}

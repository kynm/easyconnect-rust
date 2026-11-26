use crate::app::AppState;
use crate::error::AppResult;
use axum::extract::State;
use axum::http::header::HOST;
use axum::http::{HeaderMap, HeaderValue};
use axum::response::IntoResponse;
use axum::routing::get;
use axum::{Json, Router};
use serde_json::json;
use sqlx::FromRow;

pub fn router() -> Router<AppState> {
    Router::new().route("/manifest.webmanifest", get(manifest))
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

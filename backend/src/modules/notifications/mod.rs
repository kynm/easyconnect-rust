use crate::app::AppState;
use crate::error::{AppError, AppResult};
use crate::modules::auth::AuthContext;
use crate::shared::{ApiResponse, is_valid_public_id, new_public_id};
use axum::extract::{Path, State};
use axum::routing::{get, post};
use axum::{Json, Router};
use serde::{Deserialize, Serialize};
use serde_json::json;
use sha2::{Digest, Sha256};
use sqlx::FromRow;
use utoipa::ToSchema;

pub mod web_push;

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/api/v1/notifications", get(list_notifications))
        .route("/api/v1/notifications/unread-count", get(unread_count))
        .route("/api/v1/notifications/read-all", post(mark_all_read))
        .route("/api/v1/notifications/{public_id}/read", post(mark_read))
        .route("/api/v1/notifications/push-config", get(push_config))
        .route("/api/v1/notifications/push-subscribe", post(push_subscribe))
        .route(
            "/api/v1/notifications/push-unsubscribe",
            post(push_unsubscribe),
        )
}

#[derive(Debug, Serialize, FromRow, ToSchema)]
pub struct NotificationItemDto {
    pub public_id: String,
    pub title: String,
    pub body: String,
    #[sqlx(rename = "type")]
    pub notification_type: String,
    pub priority: String,
    pub action_url: Option<String>,
    pub read_at: Option<chrono::DateTime<chrono::Utc>>,
    pub created_at: Option<chrono::DateTime<chrono::Utc>>,
}

#[utoipa::path(get, path = "/api/v1/notifications", responses((status = 200, body = ApiResponse<Vec<NotificationItemDto>>)))]
pub async fn list_notifications(
    State(state): State<AppState>,
    auth: AuthContext,
) -> AppResult<Json<ApiResponse<Vec<NotificationItemDto>>>> {
    let items = sqlx::query_as::<_, NotificationItemDto>(
        "SELECT nr.public_id, n.title, n.body, n.type, n.priority, n.action_url, nr.read_at, nr.created_at
         FROM notification_recipients nr
         JOIN notifications n ON n.id = nr.notification_id
         WHERE nr.user_id = ?
         ORDER BY nr.created_at DESC
         LIMIT 50",
    )
    .bind(auth.user_id)
    .fetch_all(&state.db)
    .await?;

    Ok(Json(ApiResponse::ok(items)))
}

#[utoipa::path(get, path = "/api/v1/notifications/unread-count", responses((status = 200)))]
pub async fn unread_count(
    State(state): State<AppState>,
    auth: AuthContext,
) -> AppResult<Json<ApiResponse<serde_json::Value>>> {
    let count: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM notification_recipients WHERE user_id = ? AND read_at IS NULL",
    )
    .bind(auth.user_id)
    .fetch_one(&state.db)
    .await?;

    Ok(Json(ApiResponse::ok(json!({ "unread_count": count }))))
}

#[utoipa::path(post, path = "/api/v1/notifications/{public_id}/read", responses((status = 200)))]
pub async fn mark_read(
    State(state): State<AppState>,
    auth: AuthContext,
    Path(public_id): Path<String>,
) -> AppResult<Json<ApiResponse<serde_json::Value>>> {
    if !is_valid_public_id(&public_id) {
        return Err(AppError::NotFound("Không tìm thấy thông báo.".to_string()));
    }

    let affected = sqlx::query(
        "UPDATE notification_recipients SET read_at = COALESCE(read_at, NOW()), updated_at = NOW()
         WHERE public_id = ? AND user_id = ?",
    )
    .bind(&public_id)
    .bind(auth.user_id)
    .execute(&state.db)
    .await?
    .rows_affected();

    if affected == 0 {
        return Err(AppError::NotFound("Không tìm thấy thông báo.".to_string()));
    }

    Ok(Json(ApiResponse::ok(json!({ "read": true }))))
}

#[utoipa::path(post, path = "/api/v1/notifications/read-all", responses((status = 200)))]
pub async fn mark_all_read(
    State(state): State<AppState>,
    auth: AuthContext,
) -> AppResult<Json<ApiResponse<serde_json::Value>>> {
    sqlx::query(
        "UPDATE notification_recipients SET read_at = NOW(), updated_at = NOW()
         WHERE user_id = ? AND read_at IS NULL",
    )
    .bind(auth.user_id)
    .execute(&state.db)
    .await?;

    Ok(Json(ApiResponse::ok(json!({ "all_read": true }))))
}

pub async fn push_config(
    State(state): State<AppState>,
    _auth: AuthContext,
) -> AppResult<Json<ApiResponse<serde_json::Value>>> {
    let public_key = web_push::configuration(&state.config).map(|(public_key, _, _)| public_key);
    Ok(Json(ApiResponse::ok(json!({
        "enabled": public_key.is_some(),
        "vapid_public_key": public_key
    }))))
}

#[derive(Debug, Deserialize)]
pub struct PushSubscribeRequest {
    pub endpoint: String,
    pub public_key: String,
    pub auth_token: String,
    pub content_encoding: Option<String>,
    pub device_type: Option<String>,
}

pub async fn push_subscribe(
    State(state): State<AppState>,
    auth: AuthContext,
    Json(payload): Json<PushSubscribeRequest>,
) -> AppResult<Json<ApiResponse<serde_json::Value>>> {
    if web_push::configuration(&state.config).is_none() {
        return Err(AppError::ServiceUnavailable(
            "Thông báo trình duyệt chưa được cấu hình.".into(),
        ));
    }
    if !web_push::valid_endpoint(payload.endpoint.trim()) {
        return Err(AppError::Validation(
            "Dịch vụ thông báo của trình duyệt chưa được hỗ trợ.".to_string(),
        ));
    }
    let public_key = web_push::canonical_key(&payload.public_key, 65)
        .ok_or_else(|| AppError::Validation("Khóa thiết bị không hợp lệ.".into()))?;
    let auth_token = web_push::canonical_key(&payload.auth_token, 16)
        .ok_or_else(|| AppError::Validation("Mã thiết bị không hợp lệ.".into()))?;
    let endpoint_hash = hex::encode(Sha256::digest(payload.endpoint.trim().as_bytes()));
    let pub_id = new_public_id();
    let encoding = payload.content_encoding.as_deref().unwrap_or("aes128gcm");
    if !matches!(encoding, "aes128gcm" | "aesgcm")
        || payload
            .device_type
            .as_ref()
            .is_some_and(|kind| kind.chars().count() > 30)
    {
        return Err(AppError::Validation(
            "Định dạng thông báo không hợp lệ.".into(),
        ));
    }
    let mut tx = state.db.begin().await?;

    sqlx::query(
        "INSERT INTO push_subscriptions
         (public_id, user_id, endpoint, endpoint_hash, public_key, auth_token, content_encoding, device_type, last_active_at, created_at, updated_at)
         VALUES (?, ?, ?, ?, ?, ?, ?, ?, NOW(), NOW(), NOW())
         ON DUPLICATE KEY UPDATE
           public_key = VALUES(public_key), auth_token = VALUES(auth_token),
           content_encoding = VALUES(content_encoding), device_type = VALUES(device_type),
           last_active_at = NOW(), updated_at = NOW()",
    )
    .bind(&pub_id)
    .bind(auth.user_id)
    .bind(payload.endpoint.trim())
    .bind(&endpoint_hash)
    .bind(public_key)
    .bind(auth_token)
    .bind(encoding)
    .bind(payload.device_type.as_deref())
    .execute(&mut *tx)
    .await?;
    let public_id: String = sqlx::query_scalar(
        "SELECT public_id FROM push_subscriptions WHERE user_id = ? AND endpoint_hash = ?",
    )
    .bind(auth.user_id)
    .bind(&endpoint_hash)
    .fetch_one(&mut *tx)
    .await?;
    tx.commit().await?;

    Ok(Json(ApiResponse::ok(
        json!({ "subscribed": true, "public_id": public_id }),
    )))
}

#[derive(Debug, Deserialize)]
pub struct PushUnsubscribeRequest {
    pub endpoint: String,
}

pub async fn push_unsubscribe(
    State(state): State<AppState>,
    auth: AuthContext,
    Json(payload): Json<PushUnsubscribeRequest>,
) -> AppResult<Json<ApiResponse<serde_json::Value>>> {
    if payload.endpoint.len() > 2048 || payload.endpoint.trim().is_empty() {
        return Err(AppError::Validation(
            "Địa chỉ thiết bị không hợp lệ.".into(),
        ));
    }
    let endpoint_hash = hex::encode(Sha256::digest(payload.endpoint.trim().as_bytes()));
    sqlx::query("DELETE FROM push_subscriptions WHERE endpoint_hash = ? AND user_id = ?")
        .bind(&endpoint_hash)
        .bind(auth.user_id)
        .execute(&state.db)
        .await?;
    Ok(Json(ApiResponse::ok(json!({ "unsubscribed": true }))))
}

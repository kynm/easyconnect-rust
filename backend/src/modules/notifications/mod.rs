use crate::app::AppState;
use crate::error::{AppError, AppResult};
use crate::modules::auth::AuthContext;
use crate::shared::{ApiResponse, is_valid_public_id};
use axum::extract::{Path, State};
use axum::routing::{get, post};
use axum::{Json, Router};
use serde::Serialize;
use serde_json::json;
use sqlx::FromRow;
use utoipa::ToSchema;

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/api/v1/notifications", get(list_notifications))
        .route("/api/v1/notifications/unread-count", get(unread_count))
        .route("/api/v1/notifications/read-all", post(mark_all_read))
        .route("/api/v1/notifications/{public_id}/read", post(mark_read))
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
    let updated = sqlx::query(
        "UPDATE notification_recipients SET read_at = NOW(), updated_at = NOW()
         WHERE user_id = ? AND read_at IS NULL",
    )
    .bind(auth.user_id)
    .execute(&state.db)
    .await?
    .rows_affected();

    Ok(Json(ApiResponse::ok(json!({ "marked_read": updated }))))
}

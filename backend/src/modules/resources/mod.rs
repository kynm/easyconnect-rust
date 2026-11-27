use crate::app::AppState;
use crate::error::{AppError, AppResult};
use crate::modules::auth::AuthContext;
use crate::shared::{ApiResponse, new_public_id};
use axum::extract::State;
use axum::routing::get;
use axum::{Json, Router};
use chrono::NaiveDate;
use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use utoipa::ToSchema;
use validator::Validate;

mod class_lessons;
mod feed;
pub mod storage;

pub(crate) const FEED_UPLOAD_LIMIT: usize = feed::UPLOAD_LIMIT;

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/api/v1/lessons", get(list_lessons).post(create_lesson))
        .merge(class_lessons::router())
        .merge(feed::router())
        .merge(storage::storage_router())
}

#[derive(Debug, Serialize, FromRow, ToSchema)]
pub struct LessonDto {
    pub public_id: String,
    pub title: String,
    #[sqlx(rename = "type")]
    pub lesson_type: String,
    pub description: Option<String>,
    pub topic: Option<String>,
    pub status: String,
    pub teaching_date: Option<NaiveDate>,
}

#[utoipa::path(get, path = "/api/v1/lessons", responses((status = 200, body = ApiResponse<Vec<LessonDto>>)))]
pub async fn list_lessons(
    State(state): State<AppState>,
    auth: AuthContext,
) -> AppResult<Json<ApiResponse<Vec<LessonDto>>>> {
    auth.require_role("teacher")?;
    let rows = sqlx::query_as::<_, LessonDto>(
        "SELECT public_id, title, type, description, topic, status, teaching_date
         FROM lessons
         WHERE owner_teacher_id = ? AND deleted_at IS NULL
           AND (? IS NULL OR workspace_id = ? OR workspace_id IS NULL)
         ORDER BY COALESCE(teaching_date, DATE(created_at)) DESC, created_at DESC, id DESC",
    )
    .bind(auth.user_id)
    .bind(auth.active_workspace_id)
    .bind(auth.active_workspace_id)
    .fetch_all(&state.db)
    .await?;

    Ok(Json(ApiResponse::ok(rows)))
}

#[derive(Debug, Deserialize, Validate, ToSchema)]
pub struct CreateLessonRequest {
    #[validate(length(min = 2, max = 200))]
    pub title: String,
    pub lesson_type: Option<String>,
    pub description: Option<String>,
    pub topic: Option<String>,
    pub teaching_date: Option<NaiveDate>,
}

#[utoipa::path(post, path = "/api/v1/lessons", request_body = CreateLessonRequest, responses((status = 200, body = ApiResponse<LessonDto>)))]
pub async fn create_lesson(
    State(state): State<AppState>,
    auth: AuthContext,
    Json(payload): Json<CreateLessonRequest>,
) -> AppResult<Json<ApiResponse<LessonDto>>> {
    auth.require_role("teacher")?;
    payload
        .validate()
        .map_err(|e| AppError::Validation(e.to_string()))?;

    let lesson_type = payload
        .lesson_type
        .as_deref()
        .unwrap_or("LECTURE")
        .to_ascii_uppercase();
    let public_id = new_public_id();

    sqlx::query(
        "INSERT INTO lessons (public_id, owner_teacher_id, workspace_id, title, type, description, topic, status, teaching_date, created_at, updated_at)
         VALUES (?, ?, ?, ?, ?, ?, ?, 'PUBLISHED', ?, NOW(), NOW())",
    )
    .bind(&public_id)
    .bind(auth.user_id)
    .bind(auth.active_workspace_id)
    .bind(payload.title.trim())
    .bind(&lesson_type)
    .bind(payload.description.as_deref())
    .bind(payload.topic.as_deref())
    .bind(payload.teaching_date)
    .execute(&state.db)
    .await?;

    Ok(Json(ApiResponse::ok(LessonDto {
        public_id,
        title: payload.title.trim().to_string(),
        lesson_type,
        description: payload.description,
        topic: payload.topic,
        status: "PUBLISHED".to_string(),
        teaching_date: payload.teaching_date,
    })))
}

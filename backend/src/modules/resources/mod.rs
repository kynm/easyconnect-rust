use crate::app::AppState;
use crate::error::{AppError, AppResult};
use crate::modules::auth::AuthContext;
use crate::shared::{ApiResponse, is_valid_public_id, new_public_id};
use axum::extract::{Path, State};
use axum::routing::get;
use axum::{Json, Router};
use chrono::NaiveDate;
use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use utoipa::ToSchema;
use validator::Validate;

pub mod storage;

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/api/v1/lessons", get(list_lessons).post(create_lesson))
        .route(
            "/api/v1/classes/{class_public_id}/feed",
            get(list_class_feed).post(create_class_post),
        )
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

#[derive(Debug, Serialize, FromRow, ToSchema)]
pub struct ClassPostDto {
    pub public_id: String,
    pub author_public_id: String,
    pub author_name: String,
    pub content: String,
    pub is_pinned: bool,
    pub created_at: Option<chrono::DateTime<chrono::Utc>>,
}

#[utoipa::path(get, path = "/api/v1/classes/{class_public_id}/feed", responses((status = 200, body = ApiResponse<Vec<ClassPostDto>>)))]
pub async fn list_class_feed(
    State(state): State<AppState>,
    auth: AuthContext,
    Path(class_public_id): Path<String>,
) -> AppResult<Json<ApiResponse<Vec<ClassPostDto>>>> {
    if !is_valid_public_id(&class_public_id) {
        return Err(AppError::NotFound("Không tìm thấy lớp học.".to_string()));
    }

    let class_id: Option<u64> = sqlx::query_scalar(
        "SELECT c.id FROM classes c
         LEFT JOIN class_members cm ON cm.class_id = c.id AND cm.user_id = ? AND cm.status = 'ACTIVE'
         WHERE c.public_id = ? AND (c.owner_teacher_id = ? OR cm.id IS NOT NULL)
         LIMIT 1",
    )
    .bind(auth.user_id)
    .bind(&class_public_id)
    .bind(auth.user_id)
    .fetch_optional(&state.db)
    .await?;

    let class_id = class_id.ok_or_else(|| {
        AppError::Forbidden("Bạn không có quyền xem bảng tin lớp này.".to_string())
    })?;

    let posts = sqlx::query_as::<_, ClassPostDto>(
        "SELECT cp.public_id, u.public_id AS author_public_id, u.name AS author_name,
                cp.content, (cp.is_pinned != 0) AS is_pinned, cp.created_at
         FROM class_posts cp
         JOIN users u ON u.id = cp.user_id
         WHERE cp.class_id = ? AND cp.deleted_at IS NULL AND cp.is_hidden = 0
         ORDER BY cp.is_pinned DESC, cp.created_at DESC
         LIMIT 50",
    )
    .bind(class_id)
    .fetch_all(&state.db)
    .await?;

    Ok(Json(ApiResponse::ok(posts)))
}

#[derive(Debug, Deserialize, Validate, ToSchema)]
pub struct CreatePostRequest {
    #[validate(length(min = 1, max = 10000))]
    pub content: String,
}

#[utoipa::path(post, path = "/api/v1/classes/{class_public_id}/feed", request_body = CreatePostRequest, responses((status = 200, body = ApiResponse<ClassPostDto>)))]
pub async fn create_class_post(
    State(state): State<AppState>,
    auth: AuthContext,
    Path(class_public_id): Path<String>,
    Json(payload): Json<CreatePostRequest>,
) -> AppResult<Json<ApiResponse<ClassPostDto>>> {
    if !is_valid_public_id(&class_public_id) {
        return Err(AppError::NotFound("Không tìm thấy lớp học.".to_string()));
    }
    payload
        .validate()
        .map_err(|e| AppError::Validation(e.to_string()))?;

    #[derive(FromRow)]
    struct ClassPerm {
        id: u64,
        owner_teacher_id: u64,
        allow_student_posts: i8,
        member_role: Option<String>,
    }

    let cls = sqlx::query_as::<_, ClassPerm>(
        "SELECT c.id, c.owner_teacher_id, c.allow_student_posts, cm.role AS member_role
         FROM classes c
         LEFT JOIN class_members cm ON cm.class_id = c.id AND cm.user_id = ? AND cm.status = 'ACTIVE'
         WHERE c.public_id = ? AND (c.owner_teacher_id = ? OR cm.id IS NOT NULL)
         LIMIT 1",
    )
    .bind(auth.user_id)
    .bind(&class_public_id)
    .bind(auth.user_id)
    .fetch_optional(&state.db)
    .await?
    .ok_or_else(|| AppError::Forbidden("Bạn không có quyền đăng bài trong lớp này.".to_string()))?;

    let is_staff = cls.owner_teacher_id == auth.user_id
        || matches!(
            cls.member_role.as_deref(),
            Some("OWNER" | "TEACHER" | "ASSISTANT")
        );
    if !is_staff && cls.allow_student_posts == 0 {
        return Err(AppError::Forbidden(
            "Giáo viên đã tắt quyền đăng bài của học sinh trong lớp này.".to_string(),
        ));
    }

    let public_id = new_public_id();
    let author_type = if is_staff { "TEACHER" } else { "STUDENT" };
    sqlx::query(
        "INSERT INTO class_posts (public_id, class_id, user_id, author_type, author_id, content, is_pinned, is_hidden, created_at, updated_at)
         VALUES (?, ?, ?, ?, ?, ?, 0, 0, NOW(), NOW())",
    )
    .bind(&public_id)
    .bind(cls.id)
    .bind(auth.user_id)
    .bind(author_type)
    .bind(auth.user_id)
    .bind(payload.content.trim())
    .execute(&state.db)
    .await?;

    Ok(Json(ApiResponse::ok(ClassPostDto {
        public_id,
        author_public_id: auth.public_id,
        author_name: auth.name,
        content: payload.content.trim().to_string(),
        is_pinned: false,
        created_at: Some(chrono::Utc::now()),
    })))
}

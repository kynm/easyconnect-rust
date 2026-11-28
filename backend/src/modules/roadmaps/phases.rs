use super::{CreatePhaseRequest, RoadmapPhaseDto};
use crate::app::AppState;
use crate::error::{AppError, AppResult};
use crate::modules::auth::AuthContext;
use crate::security::audit::record_audit;
use crate::shared::{ApiResponse, is_valid_public_id};
use axum::extract::{Path, State};
use axum::routing::patch;
use axum::{Json, Router};
use serde::Deserialize;
use serde_json::json;
use sqlx::{MySql, MySqlConnection, QueryBuilder};
use std::collections::HashSet;
use validator::Validate;

pub(super) fn router() -> Router<AppState> {
    Router::new()
        .route(
            "/api/v1/classes/{class}/roadmap/{phase}",
            patch(update).delete(remove),
        )
        .route(
            "/api/v1/classes/{class}/roadmap/{phase}/completion",
            patch(complete),
        )
        .route("/api/v1/classes/{class}/roadmap/reorder", patch(reorder))
}

pub(super) async fn lock_staff_class(
    conn: &mut MySqlConnection,
    auth: &AuthContext,
    class: &str,
) -> AppResult<u64> {
    auth.require_role("teacher")?;
    if !is_valid_public_id(class) {
        return Err(AppError::NotFound("Không tìm thấy lớp học.".into()));
    }
    sqlx::query_scalar(
        "SELECT c.id FROM classes c LEFT JOIN class_members cm ON cm.class_id = c.id
         AND cm.user_id = ? AND cm.status = 'ACTIVE' AND cm.role IN ('OWNER','TEACHER','ASSISTANT')
         WHERE c.public_id = ? AND (c.workspace_id = ? OR c.workspace_id IS NULL)
           AND (c.owner_teacher_id = ? OR cm.id IS NOT NULL)
         LIMIT 1 FOR UPDATE",
    )
    .bind(auth.user_id)
    .bind(class)
    .bind(auth.active_workspace_id)
    .bind(auth.user_id)
    .fetch_optional(conn)
    .await?
    .ok_or_else(|| AppError::Forbidden("Bạn không có quyền quản lý lớp học này.".into()))
}

async fn phase_by_public_id(
    conn: &mut MySqlConnection,
    class_id: u64,
    phase: &str,
) -> AppResult<RoadmapPhaseDto> {
    let not_found = || AppError::NotFound("Không tìm thấy giai đoạn lộ trình.".into());
    if !is_valid_public_id(phase) {
        return Err(not_found());
    }
    sqlx::query_as(
        "SELECT public_id, title, expected_completion_date, (is_completed <> 0) AS is_completed,
                sort_order, note
         FROM class_roadmaps WHERE class_id = ? AND public_id = ? FOR UPDATE",
    )
    .bind(class_id)
    .bind(phase)
    .fetch_optional(conn)
    .await?
    .ok_or_else(not_found)
}

async fn remove(
    State(state): State<AppState>,
    auth: AuthContext,
    Path((class, phase)): Path<(String, String)>,
) -> AppResult<Json<ApiResponse<()>>> {
    let mut tx = state.db.begin().await?;
    let class_id = lock_staff_class(&mut tx, &auth, &class).await?;
    let existing = phase_by_public_id(&mut tx, class_id, &phase).await?;
    sqlx::query("DELETE FROM class_roadmaps WHERE class_id = ? AND public_id = ?")
        .bind(class_id)
        .bind(&existing.public_id)
        .execute(&mut *tx)
        .await?;
    sqlx::query(
        "UPDATE class_roadmaps p JOIN (
           SELECT id, ROW_NUMBER() OVER (ORDER BY sort_order, id) AS position FROM class_roadmaps WHERE class_id = ?
         ) ordered ON ordered.id = p.id SET p.sort_order = ordered.position WHERE p.class_id = ?",
    ).bind(class_id).bind(class_id).execute(&mut *tx).await?;
    tx.commit().await?;
    record_audit(
        &state.db,
        Some(auth.user_id),
        "CLASS_ROADMAP_PHASE_DELETE",
        Some("class"),
        Some(class_id),
        json!({"phase_public_id":existing.public_id}),
        None,
        None,
    )
    .await;
    Ok(Json(ApiResponse::ok(())))
}

async fn update(
    State(state): State<AppState>,
    auth: AuthContext,
    Path((class, phase)): Path<(String, String)>,
    Json(mut payload): Json<CreatePhaseRequest>,
) -> AppResult<Json<ApiResponse<RoadmapPhaseDto>>> {
    payload.title = payload.title.trim().to_owned();
    payload
        .validate()
        .map_err(|err| AppError::Validation(err.to_string()))?;
    let note = payload
        .note
        .as_deref()
        .map(str::trim)
        .filter(|note| !note.is_empty());
    if note.is_some_and(|note| note.chars().count() > 1000) {
        return Err(AppError::Validation(
            "Ghi chú không vượt quá 1000 ký tự.".into(),
        ));
    }
    let mut tx = state.db.begin().await?;
    let class_id = lock_staff_class(&mut tx, &auth, &class).await?;
    let mut updated = phase_by_public_id(&mut tx, class_id, &phase).await?;
    sqlx::query(
        "UPDATE class_roadmaps SET title = ?, expected_completion_date = ?, note = ?, updated_at = NOW()
         WHERE class_id = ? AND public_id = ?",
    )
    .bind(&payload.title).bind(payload.expected_completion_date).bind(note)
    .bind(class_id).bind(&phase).execute(&mut *tx).await?;
    tx.commit().await?;
    updated.title = payload.title;
    updated.expected_completion_date = payload.expected_completion_date;
    updated.note = note.map(str::to_owned);
    Ok(Json(ApiResponse::ok(updated)))
}

#[derive(Deserialize)]
struct Completion {
    is_completed: bool,
}

async fn complete(
    State(state): State<AppState>,
    auth: AuthContext,
    Path((class, phase)): Path<(String, String)>,
    Json(payload): Json<Completion>,
) -> AppResult<Json<ApiResponse<RoadmapPhaseDto>>> {
    let mut tx = state.db.begin().await?;
    let class_id = lock_staff_class(&mut tx, &auth, &class).await?;
    let mut updated = phase_by_public_id(&mut tx, class_id, &phase).await?;
    if updated.is_completed != payload.is_completed {
        sqlx::query(
            "UPDATE class_roadmaps SET is_completed = ?, completed_at = IF(?, NOW(), NULL),
                    completed_by = ?, updated_at = NOW() WHERE class_id = ? AND public_id = ?",
        )
        .bind(payload.is_completed)
        .bind(payload.is_completed)
        .bind(payload.is_completed.then_some(auth.user_id))
        .bind(class_id)
        .bind(&phase)
        .execute(&mut *tx)
        .await?;
        updated.is_completed = payload.is_completed;
    }
    tx.commit().await?;
    Ok(Json(ApiResponse::ok(updated)))
}

#[derive(Deserialize)]
struct SortRow {
    public_id: String,
    sort_order: i32,
}

#[derive(Deserialize)]
struct Reorder {
    items: Vec<SortRow>,
}

async fn reorder(
    State(state): State<AppState>,
    auth: AuthContext,
    Path(class): Path<String>,
    Json(mut payload): Json<Reorder>,
) -> AppResult<Json<ApiResponse<Vec<RoadmapPhaseDto>>>> {
    let mut tx = state.db.begin().await?;
    let class_id = lock_staff_class(&mut tx, &auth, &class).await?;
    let current: Vec<String> =
        sqlx::query_scalar("SELECT public_id FROM class_roadmaps WHERE class_id = ? FOR UPDATE")
            .bind(class_id)
            .fetch_all(&mut *tx)
            .await?;
    let current: HashSet<&str> = current.iter().map(String::as_str).collect();
    payload.items.sort_unstable_by_key(|item| item.sort_order);
    let requested: HashSet<&str> = payload
        .items
        .iter()
        .map(|item| item.public_id.as_str())
        .collect();
    if requested.is_empty()
        || current != requested
        || requested.len() != payload.items.len()
        || payload
            .items
            .iter()
            .enumerate()
            .any(|(index, item)| i32::try_from(index + 1) != Ok(item.sort_order))
    {
        return Err(AppError::Validation(
            "Lộ trình đã thay đổi hoặc có mục ngoài lớp. Vui lòng tải lại trang.".into(),
        ));
    }
    let mut update =
        QueryBuilder::<MySql>::new("UPDATE class_roadmaps SET sort_order = CASE public_id");
    for row in payload.items {
        update
            .push(" WHEN ")
            .push_bind(row.public_id)
            .push(" THEN ")
            .push_bind(row.sort_order);
    }
    update
        .push(" ELSE sort_order END WHERE class_id = ")
        .push_bind(class_id);
    update.build().execute(&mut *tx).await?;
    let ordered = sqlx::query_as(
        "SELECT public_id, title, expected_completion_date, (is_completed <> 0) AS is_completed,
                sort_order, note
         FROM class_roadmaps WHERE class_id = ? ORDER BY sort_order, id",
    )
    .bind(class_id)
    .fetch_all(&mut *tx)
    .await?;
    tx.commit().await?;
    Ok(Json(ApiResponse::ok(ordered)))
}

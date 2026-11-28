use crate::app::AppState;
use crate::error::{AppError, AppResult};
use crate::modules::auth::AuthContext;
use crate::shared::{ApiResponse, is_valid_public_id};
use axum::extract::{Path, State};
use axum::http::header::CACHE_CONTROL;
use axum::response::IntoResponse;
use axum::routing::get;
use axum::{Json, Router};
use rust_decimal::Decimal;
use serde::Serialize;
use sqlx::FromRow;
use std::collections::HashMap;

pub(super) fn router() -> Router<AppState> {
    Router::new().route("/api/v1/classes/{class}/roadmap/{phase}/matrix", get(show))
}

#[derive(FromRow, Serialize)]
struct Column {
    public_id: String,
    title: String,
}

#[derive(FromRow, Serialize)]
struct Cell {
    student_public_id: String,
    item_public_id: String,
    status: String,
    score: Option<Decimal>,
    feedback: Option<String>,
    is_published: bool,
}

#[derive(Serialize)]
struct Row {
    student_public_id: String,
    student_name: String,
    total_assigned: usize,
    passed_count: usize,
    progress_percent: usize,
    is_completed: bool,
    items: Vec<Cell>,
}

#[derive(Serialize)]
struct Matrix {
    stage_title: String,
    sub_items: Vec<Column>,
    rows: Vec<Row>,
}

async fn show(
    State(state): State<AppState>,
    auth: AuthContext,
    Path((class, phase)): Path<(String, String)>,
) -> AppResult<impl IntoResponse> {
    auth.require_role("teacher")?;
    let missing = || AppError::NotFound("Không tìm thấy giai đoạn lộ trình.".into());
    if !is_valid_public_id(&class) || !is_valid_public_id(&phase) {
        return Err(missing());
    }
    let class = super::require_class_staff(&state, &auth, &class).await?;
    let mut tx = state.db.begin().await?;
    let (phase, title): (u64, String) =
        sqlx::query_as("SELECT id, title FROM class_roadmaps WHERE class_id = ? AND public_id = ?")
            .bind(class)
            .bind(&phase)
            .fetch_optional(&mut *tx)
            .await?
            .ok_or_else(missing)?;
    let sub_items = sqlx::query_as::<_, Column>(
        "SELECT public_id, title FROM class_roadmap_sub_items
         WHERE class_id = ? AND roadmap_id = ? AND is_active = 1 ORDER BY sort_order, id",
    )
    .bind(class)
    .bind(phase)
    .fetch_all(&mut *tx)
    .await?;
    let students: Vec<(String, String)> = sqlx::query_as(
        "SELECT u.public_id, u.name FROM class_members m JOIN users u ON u.id = m.user_id
         WHERE m.class_id = ? AND m.role = 'STUDENT' AND m.status = 'ACTIVE' ORDER BY u.name, u.public_id",
    ).bind(class).fetch_all(&mut *tx).await?;
    let cells = sqlx::query_as::<_, Cell>(
        "SELECT u.public_id AS student_public_id, i.public_id AS item_public_id,
                COALESCE(e.status, 'NOT_ASSESSED') AS status, e.score, e.feedback,
                COALESCE(e.is_published, 0) <> 0 AS is_published
         FROM class_roadmap_sub_items i JOIN roadmap_sub_item_students s ON s.sub_item_id = i.id AND s.class_id = i.class_id
         JOIN class_members m ON m.class_id = i.class_id AND m.user_id = s.student_id AND m.role = 'STUDENT' AND m.status = 'ACTIVE'
         JOIN users u ON u.id = m.user_id
         LEFT JOIN roadmap_sub_item_evaluations e ON e.sub_item_id = i.id AND e.student_id = u.id AND e.class_id = i.class_id
         WHERE i.class_id = ? AND i.roadmap_id = ? AND i.is_active = 1
         ORDER BY i.sort_order, i.id",
    ).bind(class).bind(phase).fetch_all(&mut *tx).await?;
    tx.commit().await?;
    let mut grouped = HashMap::<String, Vec<Cell>>::new();
    for cell in cells {
        grouped
            .entry(cell.student_public_id.clone())
            .or_default()
            .push(cell);
    }
    let rows = students
        .into_iter()
        .map(|(student_public_id, student_name)| {
            let items = grouped.remove(&student_public_id).unwrap_or_default();
            let passed_count = items
                .iter()
                .filter(|item| {
                    matches!(item.status.as_str(), "ACHIEVED" | "EXCELLENT" | "COMPLETED")
                })
                .count();
            let effective = items
                .iter()
                .filter(|item| item.status != "EXEMPTED")
                .count();
            let progress_percent = (passed_count * 100 + effective / 2)
                .checked_div(effective)
                .unwrap_or_default();
            Row {
                student_public_id,
                student_name,
                total_assigned: items.len(),
                passed_count,
                progress_percent,
                is_completed: effective > 0 && effective == passed_count,
                items,
            }
        })
        .collect();
    Ok((
        [(CACHE_CONTROL, "private, no-store")],
        Json(ApiResponse::ok(Matrix {
            stage_title: title,
            sub_items,
            rows,
        })),
    ))
}

use crate::app::AppState;
use crate::error::{AppError, AppResult};
use crate::modules::auth::AuthContext;
use crate::security::audit::record_audit;
use crate::shared::{ApiResponse, is_valid_public_id, new_public_id};
use axum::Json;
use axum::extract::{Path, State};
use axum::http::header::CACHE_CONTROL;
use axum::response::IntoResponse;
use chrono::{DateTime, Utc};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use serde_json::json;
use sqlx::{FromRow, MySql, QueryBuilder};
use std::collections::BTreeSet;

#[derive(Deserialize)]
pub(super) struct PublishRequest {
    class_public_id: String,
    due_at: Option<DateTime<Utc>>,
    #[serde(default = "enabled")]
    allow_late: bool,
    #[serde(default = "enabled")]
    allow_resubmit: bool,
    #[serde(default)]
    assignment_scope: AssignmentScope,
    #[serde(default)]
    student_public_ids: Vec<String>,
}

#[derive(Default, Deserialize, PartialEq)]
#[serde(rename_all = "lowercase")]
enum AssignmentScope {
    #[default]
    All,
    Selected,
}

fn enabled() -> bool {
    true
}

#[derive(Serialize, FromRow)]
pub(super) struct Publication {
    public_id: String,
    class_public_id: String,
    class_name: String,
    due_at: Option<DateTime<Utc>>,
    allow_late: bool,
    allow_resubmit: bool,
    assignment_scope: String,
    status: String,
}

pub(super) async fn publish(
    State(state): State<AppState>,
    auth: AuthContext,
    Path(assignment_public_id): Path<String>,
    Json(payload): Json<PublishRequest>,
) -> AppResult<Json<ApiResponse<Publication>>> {
    auth.require_role("teacher")?;
    if !is_valid_public_id(&assignment_public_id) || !is_valid_public_id(&payload.class_public_id) {
        return Err(AppError::Validation(
            "Bài tập hoặc lớp học không hợp lệ.".into(),
        ));
    }
    let selected = payload.assignment_scope == AssignmentScope::Selected;
    let student_public_ids: BTreeSet<&str> = payload
        .student_public_ids
        .iter()
        .map(String::as_str)
        .collect();
    if selected
        && (student_public_ids.is_empty()
            || student_public_ids.iter().any(|id| !is_valid_public_id(id)))
    {
        return Err(AppError::Validation(
            "Vui lòng chọn học sinh hợp lệ.".into(),
        ));
    }

    let mut tx = state.db.begin().await?;
    // Use the same assignment row lock as deletion to serialize both operations.
    let (assignment_id, assignment_type): (u64, String) = sqlx::query_as(
        "SELECT id, type FROM assignments
         WHERE public_id = ? AND owner_teacher_id = ?
           AND (workspace_id IS NULL OR workspace_id = ?) FOR UPDATE",
    )
    .bind(&assignment_public_id)
    .bind(auth.user_id)
    .bind(auth.active_workspace_id)
    .fetch_optional(&mut *tx)
    .await?
    .ok_or_else(|| AppError::NotFound("Không tìm thấy bài tập.".into()))?;
    if assignment_type != "HOMEWORK" {
        return Err(AppError::Validation(
            "Phát hành bài tự luận qua chức năng Kiểm tra.".into(),
        ));
    }

    let class_id: u64 = sqlx::query_scalar(
        "SELECT id FROM classes
         WHERE public_id = ? AND owner_teacher_id = ? AND status = 'ACTIVE'
           AND (workspace_id IS NULL OR workspace_id = ?) FOR UPDATE",
    )
    .bind(&payload.class_public_id)
    .bind(auth.user_id)
    .bind(auth.active_workspace_id)
    .fetch_optional(&mut *tx)
    .await?
    .ok_or_else(|| {
        AppError::NotFound("Không tìm thấy lớp đang hoạt động do bạn quản lý.".into())
    })?;

    let student_ids = if selected {
        let mut students = QueryBuilder::<MySql>::new(
            "SELECT u.id FROM users u JOIN class_members cm ON cm.user_id = u.id
             WHERE cm.role = 'STUDENT' AND cm.status = 'ACTIVE' AND cm.class_id = ",
        );
        students.push_bind(class_id).push(" AND u.public_id IN (");
        let mut ids = students.separated(", ");
        for id in &student_public_ids {
            ids.push_bind(*id);
        }
        ids.push_unseparated(") FOR UPDATE");
        let ids = students
            .build_query_scalar::<u64>()
            .fetch_all(&mut *tx)
            .await?;
        if ids.len() != student_public_ids.len() {
            return Err(AppError::Validation(
                "Học sinh được chọn phải đang học trong lớp.".into(),
            ));
        }
        ids
    } else {
        Vec::new()
    };

    let scope = if selected { "selected" } else { "all" };
    sqlx::query(
        "INSERT INTO assignment_publications
             (public_id, assignment_id, class_id, open_at, due_at, allow_late, allow_resubmit,
              assignment_scope, status, created_at, updated_at)
         VALUES (?, ?, ?, NOW(), ?, ?, ?, ?, 'PUBLISHED', NOW(), NOW()) AS incoming
         ON DUPLICATE KEY UPDATE open_at = incoming.open_at, due_at = incoming.due_at,
             allow_late = incoming.allow_late, allow_resubmit = incoming.allow_resubmit,
             assignment_scope = incoming.assignment_scope, status = incoming.status, updated_at = NOW()",
    )
    .bind(new_public_id())
    .bind(assignment_id)
    .bind(class_id)
    .bind(payload.due_at)
    .bind(payload.allow_late)
    .bind(payload.allow_resubmit)
    .bind(scope)
    .execute(&mut *tx)
    .await?;

    let publication_id: u64 = sqlx::query_scalar(
        "SELECT id FROM assignment_publications WHERE assignment_id = ? AND class_id = ?",
    )
    .bind(assignment_id)
    .bind(class_id)
    .fetch_one(&mut *tx)
    .await?;
    sqlx::query("DELETE FROM assignment_publication_students WHERE assignment_publication_id = ?")
        .bind(publication_id)
        .execute(&mut *tx)
        .await?;
    if !student_ids.is_empty() {
        let mut recipients = QueryBuilder::<MySql>::new(
            "INSERT INTO assignment_publication_students
                 (assignment_publication_id, student_id, created_at, updated_at) ",
        );
        recipients.push_values(&student_ids, |mut row, student_id| {
            row.push_bind(publication_id)
                .push_bind(*student_id)
                .push("NOW(), NOW()");
        });
        recipients.build().execute(&mut *tx).await?;
    }
    let publication = sqlx::query_as::<_, Publication>(
        "SELECT ap.public_id, c.public_id AS class_public_id, c.name AS class_name,
                ap.due_at, ap.allow_late, ap.allow_resubmit, ap.assignment_scope, ap.status
         FROM assignment_publications ap JOIN classes c ON c.id = ap.class_id WHERE ap.id = ?",
    )
    .bind(publication_id)
    .fetch_one(&mut *tx)
    .await?;
    tx.commit().await?;

    record_audit(
        &state.db,
        Some(auth.user_id),
        "ASSIGNMENT_PUBLISH",
        Some("AssignmentPublication"),
        Some(publication_id),
        json!({"assignment_scope": scope, "assigned_student_count": student_ids.len()}),
        None,
        None,
    )
    .await;

    Ok(Json(ApiResponse::ok(publication)))
}

pub(super) async fn list_publications(
    State(state): State<AppState>,
    auth: AuthContext,
    Path(assignment): Path<String>,
) -> AppResult<Json<ApiResponse<Vec<Publication>>>> {
    auth.require_role("teacher")?;
    let rows = sqlx::query_as::<_, Publication>(
        "SELECT ap.public_id, c.public_id AS class_public_id, c.name AS class_name,
                ap.due_at, ap.allow_late, ap.allow_resubmit, ap.assignment_scope, ap.status
         FROM assignment_publications ap
         JOIN assignments a ON a.id = ap.assignment_id
         JOIN classes c ON c.id = ap.class_id
         WHERE a.public_id = ? AND a.owner_teacher_id = ?
           AND (a.workspace_id IS NULL OR a.workspace_id = ?)
           AND (c.workspace_id IS NULL OR c.workspace_id = ?)
         ORDER BY ap.created_at DESC, ap.public_id DESC",
    )
    .bind(assignment)
    .bind(auth.user_id)
    .bind(auth.active_workspace_id)
    .bind(auth.active_workspace_id)
    .fetch_all(&state.db)
    .await?;
    Ok(Json(ApiResponse::ok(rows)))
}

#[derive(Serialize, FromRow)]
pub(super) struct StudentAssignment {
    public_id: String,
    class_name: String,
    title: String,
    description: Option<String>,
    instructions: Option<String>,
    assignment_type: String,
    submission_type: String,
    max_score: Decimal,
    open_at: Option<DateTime<Utc>>,
    due_at: Option<DateTime<Utc>>,
    allow_late: bool,
    allow_resubmit: bool,
    status: String,
    submission_status: Option<String>,
    submission_public_id: Option<String>,
    resubmission_locked: bool,
    content: Option<String>,
    score: Option<Decimal>,
    feedback: Option<String>,
    submitted_files: sqlx::types::Json<Vec<serde_json::Value>>,
    #[serde(serialize_with = "super::essays::serialize_links")]
    prompt_files: Option<sqlx::types::Json<Vec<super::essays::Attachment>>>,
    #[serde(serialize_with = "super::essays::serialize_links")]
    feedback_files: Option<sqlx::types::Json<Vec<super::essays::Attachment>>>,
}

pub(super) async fn list_student_assignments(
    State(state): State<AppState>,
    auth: AuthContext,
) -> AppResult<impl IntoResponse> {
    auth.require_role("student")?;
    let rows = sqlx::query_as::<_, StudentAssignment>(
        "SELECT ap.public_id, c.name AS class_name, a.title, a.description, a.instructions,
                a.type AS assignment_type, a.submission_type, a.max_score,
                ap.open_at, ap.due_at, ap.allow_late, ap.allow_resubmit, ap.status,
                s.status AS submission_status, s.public_id AS submission_public_id,
                (s.draft_score IS NOT NULL OR s.score IS NOT NULL) AS resubmission_locked, s.content,
                CASE WHEN a.type = 'ESSAY' THEN a.attachments END AS prompt_files,
                CASE WHEN a.type = 'ESSAY' AND s.result_published_at IS NOT NULL THEN s.feedback_files END AS feedback_files,
                CASE WHEN a.type != 'ESSAY' OR s.result_published_at IS NOT NULL THEN s.score END AS score,
                CASE WHEN a.type != 'ESSAY' OR s.result_published_at IS NOT NULL THEN s.feedback END AS feedback,
                COALESCE((SELECT JSON_ARRAYAGG(JSON_OBJECT('public_id', sf.public_id,
                    'filename', sf.original_filename, 'version', sf.version))
                    FROM submission_files sf WHERE sf.submission_id = s.id AND sf.archived_at IS NULL), JSON_ARRAY()) AS submitted_files
         FROM assignment_publications ap
         JOIN assignments a ON a.id = ap.assignment_id
         JOIN classes c ON c.id = ap.class_id
         JOIN class_members cm ON cm.class_id = ap.class_id AND cm.user_id = ?
             AND cm.role = 'STUDENT' AND cm.status = 'ACTIVE'
         LEFT JOIN assignment_publication_students aps ON aps.assignment_publication_id = ap.id
             AND aps.student_id = cm.user_id
         LEFT JOIN submissions s ON s.assignment_publication_id = ap.id
             AND s.student_id = cm.user_id AND s.deleted_at IS NULL
         WHERE (ap.status = 'PUBLISHED' OR (ap.status = 'CLOSED' AND a.type = 'ESSAY'))
           AND (ap.assignment_scope IS NULL OR ap.assignment_scope = 'all'
                OR (ap.assignment_scope = 'selected' AND aps.id IS NOT NULL))
         ORDER BY ap.created_at DESC, ap.public_id DESC",
    )
    .bind(auth.user_id)
    .fetch_all(&state.db)
    .await?;
    Ok((
        [(CACHE_CONTROL, "private, no-store")],
        Json(ApiResponse::ok(rows)),
    ))
}

#[derive(Serialize, FromRow)]
pub(super) struct TeacherSubmission {
    public_id: String,
    student_name: String,
    status: String,
    content: Option<String>,
    score: Option<Decimal>,
    feedback: Option<String>,
    submitted_files: sqlx::types::Json<Vec<serde_json::Value>>,
    draft_score: Option<Decimal>,
    draft_feedback: Option<String>,
    #[serde(serialize_with = "super::essays::serialize_links")]
    feedback_files: Option<sqlx::types::Json<Vec<super::essays::Attachment>>>,
}

pub(super) async fn list_submissions(
    State(state): State<AppState>,
    auth: AuthContext,
    Path(publication): Path<String>,
) -> AppResult<impl IntoResponse> {
    auth.require_role("teacher")?;
    let rows = sqlx::query_as::<_, TeacherSubmission>(
        "SELECT s.public_id, u.name AS student_name, s.status, s.content, s.score, s.feedback, s.draft_score,
                s.draft_feedback, COALESCE(s.draft_feedback_files, s.feedback_files) AS feedback_files,
                COALESCE((SELECT JSON_ARRAYAGG(JSON_OBJECT('public_id', sf.public_id,
                    'filename', sf.original_filename, 'version', sf.version))
                    FROM submission_files sf WHERE sf.submission_id = s.id AND sf.archived_at IS NULL), JSON_ARRAY()) AS submitted_files
         FROM submissions s
         JOIN users u ON u.id = s.student_id
         JOIN assignment_publications ap ON ap.id = s.assignment_publication_id
         JOIN classes c ON c.id = ap.class_id
         WHERE ap.public_id = ? AND s.deleted_at IS NULL
           AND (c.workspace_id IS NULL OR c.workspace_id = ?)
           AND (c.owner_teacher_id = ? OR EXISTS (
               SELECT 1 FROM class_members cm WHERE cm.class_id = c.id AND cm.user_id = ?
                 AND cm.status = 'ACTIVE' AND cm.role IN ('OWNER','TEACHER','ASSISTANT')))
         ORDER BY s.submitted_at DESC, s.public_id DESC",
    )
    .bind(publication)
    .bind(auth.active_workspace_id)
    .bind(auth.user_id)
    .bind(auth.user_id)
    .fetch_all(&state.db)
    .await?;
    Ok((
        [(CACHE_CONTROL, "private, no-store")],
        Json(ApiResponse::ok(rows)),
    ))
}

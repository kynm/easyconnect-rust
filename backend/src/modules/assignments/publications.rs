use crate::app::AppState;
use crate::error::{AppError, AppResult};
use crate::modules::auth::AuthContext;
use crate::security::audit::record_audit;
use crate::shared::{ApiResponse, is_valid_public_id, new_public_id};
use axum::Json;
use axum::extract::{Path, Query, State};
use axum::http::header::CACHE_CONTROL;
use axum::response::IntoResponse;
use chrono::{DateTime, Utc};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use serde_json::json;
use sqlx::{FromRow, MySql, MySqlConnection, QueryBuilder};
use std::collections::BTreeSet;

#[derive(Deserialize)]
pub(super) struct PublishRequest {
    class_public_id: String,
    open_at: Option<DateTime<Utc>>,
    due_at: Option<DateTime<Utc>>,
    #[serde(default = "enabled")]
    allow_late: bool,
    #[serde(default = "enabled")]
    allow_resubmit: bool,
    #[serde(default)]
    assignment_scope: AssignmentScope,
    #[serde(default)]
    student_public_ids: Vec<String>,
    status: Option<String>,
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

async fn selected_students(
    conn: &mut MySqlConnection,
    class_id: u64,
    selected: bool,
    public_ids: &[String],
) -> AppResult<Vec<u64>> {
    if !selected {
        return Ok(vec![]);
    }
    let public_ids: BTreeSet<&str> = public_ids.iter().map(String::as_str).collect();
    if public_ids.is_empty() || public_ids.iter().any(|id| !is_valid_public_id(id)) {
        return Err(AppError::Validation(
            "Vui lòng chọn học sinh hợp lệ.".into(),
        ));
    }
    let mut students = QueryBuilder::<MySql>::new(
        "SELECT u.id FROM users u JOIN class_members cm ON cm.user_id = u.id
         WHERE cm.role = 'STUDENT' AND cm.status = 'ACTIVE' AND cm.class_id = ",
    );
    students.push_bind(class_id).push(" AND u.public_id IN (");
    let mut ids = students.separated(", ");
    for id in &public_ids {
        ids.push_bind(*id);
    }
    ids.push_unseparated(") FOR UPDATE");
    let ids = students.build_query_scalar::<u64>().fetch_all(conn).await?;
    if ids.len() != public_ids.len() {
        return Err(AppError::Validation(
            "Học sinh được chọn phải đang học trong lớp.".into(),
        ));
    }
    Ok(ids)
}

async fn replace_recipients(
    conn: &mut MySqlConnection,
    publication: u64,
    students: &[u64],
) -> AppResult<()> {
    sqlx::query("DELETE FROM assignment_publication_students WHERE assignment_publication_id = ?")
        .bind(publication)
        .execute(&mut *conn)
        .await?;
    if !students.is_empty() {
        let mut recipients = QueryBuilder::<MySql>::new(
            "INSERT INTO assignment_publication_students
                 (assignment_publication_id, student_id, created_at, updated_at) ",
        );
        recipients.push_values(students, |mut row, student| {
            row.push_bind(publication)
                .push_bind(*student)
                .push("NOW(), NOW()");
        });
        recipients.build().execute(conn).await?;
    }
    Ok(())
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
        "SELECT c.id FROM classes c
         WHERE c.public_id = ? AND c.status = 'ACTIVE'
           AND (c.workspace_id IS NULL OR c.workspace_id = ?)
           AND (c.owner_teacher_id = ? OR EXISTS (
               SELECT 1 FROM class_members cm
               WHERE cm.class_id = c.id AND cm.user_id = ? AND cm.status = 'ACTIVE'
                 AND cm.role IN ('OWNER','TEACHER','ASSISTANT')
           )) FOR UPDATE",
    )
    .bind(&payload.class_public_id)
    .bind(auth.active_workspace_id)
    .bind(auth.user_id)
    .bind(auth.user_id)
    .fetch_optional(&mut *tx)
    .await?
    .ok_or_else(|| {
        AppError::NotFound("Không tìm thấy lớp đang hoạt động do bạn quản lý.".into())
    })?;

    let student_ids =
        selected_students(&mut tx, class_id, selected, &payload.student_public_ids).await?;

    let scope = if selected { "selected" } else { "all" };
    let pub_status = match payload.status.as_deref() {
        Some("DRAFT") => "DRAFT",
        _ => "PUBLISHED",
    };
    sqlx::query(
        "INSERT INTO assignment_publications
             (public_id, assignment_id, class_id, open_at, due_at, allow_late, allow_resubmit,
              assignment_scope, status, created_at, updated_at)
         VALUES (?, ?, ?, COALESCE(?, NOW()), ?, ?, ?, ?, ?, NOW(), NOW()) AS incoming
         ON DUPLICATE KEY UPDATE open_at = incoming.open_at, due_at = incoming.due_at,
             allow_late = incoming.allow_late, allow_resubmit = incoming.allow_resubmit,
             assignment_scope = incoming.assignment_scope, status = incoming.status, updated_at = NOW()",
    )
    .bind(new_public_id())
    .bind(assignment_id)
    .bind(class_id)
    .bind(payload.open_at)
    .bind(payload.due_at)
    .bind(payload.allow_late)
    .bind(payload.allow_resubmit)
    .bind(scope)
    .bind(pub_status)
    .execute(&mut *tx)
    .await?;

    let publication_id: u64 = sqlx::query_scalar(
        "SELECT id FROM assignment_publications WHERE assignment_id = ? AND class_id = ?",
    )
    .bind(assignment_id)
    .bind(class_id)
    .fetch_one(&mut *tx)
    .await?;
    replace_recipients(&mut tx, publication_id, &student_ids).await?;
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
    Query(filter): Query<AssignmentFilter>,
) -> AppResult<impl IntoResponse> {
    auth.require_role("student")?;
    let class = filter.class_public_id.as_deref();
    if class.is_some_and(|id| !is_valid_public_id(id)) {
        return Err(AppError::NotFound("Không tìm thấy lớp học.".into()));
    }
    let rows = sqlx::query_as::<_, StudentAssignment>(
        "SELECT ap.public_id, c.name AS class_name, a.title, a.description, a.instructions,
                a.type AS assignment_type, a.submission_type, a.max_score,
                ap.open_at, ap.due_at, ap.allow_late, ap.allow_resubmit, ap.status,
                s.status AS submission_status, s.public_id AS submission_public_id,
                (s.draft_score IS NOT NULL OR s.score IS NOT NULL) AS resubmission_locked, s.content,
                a.attachments AS prompt_files,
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
           AND (? IS NULL OR c.public_id = ?)
         ORDER BY ap.created_at DESC, ap.public_id DESC",
    )
    .bind(auth.user_id)
    .bind(class)
    .bind(class)
    .fetch_all(&state.db)
    .await?;
    Ok((
        [(CACHE_CONTROL, "private, no-store")],
        Json(ApiResponse::ok(rows)),
    ))
}

#[derive(Deserialize)]
pub(super) struct AssignmentFilter {
    pub(super) class_public_id: Option<String>,
}

#[derive(Serialize, FromRow)]
struct ClassHomework {
    public_id: String,
    assignment_public_id: String,
    class_name: String,
    title: String,
    description: Option<String>,
    #[serde(serialize_with = "super::essays::serialize_links")]
    prompt_files: Option<sqlx::types::Json<Vec<super::essays::Attachment>>>,
    topic: Option<String>,
    max_score: Decimal,
    submission_type: String,
    assignment_scope: String,
    status: String,
    open_at: Option<DateTime<Utc>>,
    due_at: Option<DateTime<Utc>>,
    allow_late: bool,
    allow_resubmit: bool,
    assigned_student_ids: sqlx::types::Json<Vec<String>>,
    can_manage: bool,
    target_count: i64,
    submitted_count: i64,
    graded_count: i64,
    late_count: i64,
}

pub(super) async fn list_class_homework(
    State(state): State<AppState>,
    auth: AuthContext,
    Path(class): Path<String>,
) -> AppResult<impl IntoResponse> {
    auth.require_role("teacher")?;
    if !is_valid_public_id(&class) {
        return Err(AppError::NotFound("Không tìm thấy lớp học.".into()));
    }
    let class_id: u64 = sqlx::query_scalar(
        "SELECT c.id FROM classes c WHERE c.public_id = ? AND (c.workspace_id IS NULL OR c.workspace_id = ?)
         AND (c.owner_teacher_id = ? OR EXISTS (
           SELECT 1 FROM class_members m WHERE m.class_id = c.id AND m.user_id = ?
             AND m.status = 'ACTIVE' AND m.role IN ('OWNER','TEACHER','ASSISTANT')
         ))",
    ).bind(&class).bind(auth.active_workspace_id).bind(auth.user_id).bind(auth.user_id)
     .fetch_optional(&state.db).await?
     .ok_or_else(|| AppError::Forbidden("Bạn không có quyền xem bài tập của lớp này.".into()))?;
    let rows = sqlx::query_as::<_, ClassHomework>(
        "WITH publications AS (
            SELECT ap.id, ap.public_id, ap.assignment_id, ap.assignment_scope, ap.status,
                   ap.open_at, ap.due_at, ap.allow_late, ap.allow_resubmit, ap.created_at
            FROM assignment_publications ap WHERE ap.class_id = ?
         ), submission_counts AS (
            SELECT s.assignment_publication_id, COUNT(*) AS submitted_count,
                   COUNT(CASE WHEN s.status = 'GRADED' THEN 1 END) AS graded_count,
                   COUNT(CASE WHEN s.status = 'LATE' THEN 1 END) AS late_count
            FROM submissions s JOIN publications ap ON s.assignment_publication_id = ap.id
            WHERE s.deleted_at IS NULL GROUP BY s.assignment_publication_id
         ), target_counts AS (
            SELECT aps.assignment_publication_id, COUNT(*) AS target_count, JSON_ARRAYAGG(u.public_id) AS students
            FROM assignment_publication_students aps JOIN publications ap ON aps.assignment_publication_id = ap.id
            JOIN users u ON u.id = aps.student_id
            GROUP BY aps.assignment_publication_id
         )
         SELECT ap.public_id, a.public_id AS assignment_public_id, c.name AS class_name,
                a.title, a.description, a.attachments AS prompt_files, a.topic, a.max_score, a.submission_type,
                COALESCE(ap.assignment_scope, 'all') AS assignment_scope, ap.status, ap.open_at, ap.due_at,
                ap.allow_late, ap.allow_resubmit, COALESCE(t.students, JSON_ARRAY()) AS assigned_student_ids,
                (a.owner_teacher_id = ? AND (a.workspace_id IS NULL OR a.workspace_id <=> ?)) AS can_manage,
                CASE WHEN ap.assignment_scope = 'selected' THEN COALESCE(t.target_count, 0)
                     ELSE (SELECT COUNT(*) FROM class_members m WHERE m.class_id = c.id
                           AND m.status = 'ACTIVE' AND m.role = 'STUDENT') END AS target_count,
                COALESCE(s.submitted_count, 0) AS submitted_count, COALESCE(s.graded_count, 0) AS graded_count,
                COALESCE(s.late_count, 0) AS late_count
         FROM publications ap JOIN assignments a ON a.id = ap.assignment_id
         JOIN classes c ON c.id = ?
         LEFT JOIN submission_counts s ON s.assignment_publication_id = ap.id
         LEFT JOIN target_counts t ON t.assignment_publication_id = ap.id
         WHERE a.type = 'HOMEWORK'
         ORDER BY ap.created_at DESC, ap.public_id DESC",
    ).bind(class_id).bind(auth.user_id).bind(auth.active_workspace_id).bind(class_id)
     .fetch_all(&state.db).await?;
    Ok((
        [(CACHE_CONTROL, "private, no-store")],
        Json(ApiResponse::ok(rows)),
    ))
}

async fn lock_homework(
    conn: &mut MySqlConnection,
    auth: &AuthContext,
    class: &str,
    publication: &str,
) -> AppResult<(u64, u64, u64)> {
    auth.require_role("teacher")?;
    let missing = || AppError::NotFound("Không tìm thấy bài tập để quản lý trong lớp.".into());
    if !is_valid_public_id(class) || !is_valid_public_id(publication) {
        return Err(missing());
    }
    sqlx::query_as(
        "SELECT ap.id, a.id, c.id FROM assignment_publications ap
         JOIN assignments a ON a.id = ap.assignment_id AND a.type = 'HOMEWORK'
         JOIN classes c ON c.id = ap.class_id
         WHERE ap.public_id = ? AND c.public_id = ? AND a.owner_teacher_id = ?
           AND (a.workspace_id IS NULL OR a.workspace_id = ?)
           AND (c.workspace_id IS NULL OR c.workspace_id = ?)
           AND (c.owner_teacher_id = ? OR EXISTS (
               SELECT 1 FROM class_members m WHERE m.class_id = c.id AND m.user_id = ?
                 AND m.status = 'ACTIVE' AND m.role IN ('OWNER','TEACHER','ASSISTANT')
           )) FOR UPDATE",
    )
    .bind(publication)
    .bind(class)
    .bind(auth.user_id)
    .bind(auth.active_workspace_id)
    .bind(auth.active_workspace_id)
    .bind(auth.user_id)
    .bind(auth.user_id)
    .fetch_optional(conn)
    .await?
    .ok_or_else(missing)
}

#[derive(Deserialize)]
pub(super) struct HomeworkChange {
    title: String,
    description: Option<String>,
    topic: Option<String>,
    max_score: Decimal,
    submission_type: String,
    open_at: Option<DateTime<Utc>>,
    due_at: Option<DateTime<Utc>>,
    allow_late: bool,
    allow_resubmit: bool,
    assignment_scope: AssignmentScope,
    #[serde(default)]
    student_public_ids: Vec<String>,
    #[serde(default)]
    file_public_ids: Vec<String>,
    #[serde(default)]
    replace_prompt_files: bool,
}

pub(super) async fn update_homework(
    State(state): State<AppState>,
    auth: AuthContext,
    Path((class, publication)): Path<(String, String)>,
    Json(change): Json<HomeworkChange>,
) -> AppResult<Json<ApiResponse<()>>> {
    let mut tx = state.db.begin().await?;
    let (id, assignment, class_id) = lock_homework(&mut tx, &auth, &class, &publication).await?;
    let title = change.title.trim();
    if !(3..=255).contains(&title.chars().count())
        || change
            .description
            .as_ref()
            .is_some_and(|text| text.chars().count() > 10_000)
        || change
            .topic
            .as_ref()
            .is_some_and(|text| text.chars().count() > 255)
        || change.max_score < Decimal::ONE
        || change.max_score > Decimal::new(100, 0)
        || !matches!(
            change.submission_type.as_str(),
            "ALL" | "BOTH" | "TEXT" | "ONLINE_TEXT" | "FILE" | "FILE_UPLOAD"
        )
        || change
            .open_at
            .zip(change.due_at)
            .is_some_and(|(open, due)| due < open)
    {
        return Err(AppError::Validation(
            "Kiểm tra nội dung, thang điểm và thời hạn bài tập.".into(),
        ));
    }
    let highest: Option<Decimal> = sqlx::query_scalar(
        "SELECT MAX(s.score) FROM submissions s JOIN assignment_publications p ON p.id = s.assignment_publication_id
         WHERE p.assignment_id = ? AND s.deleted_at IS NULL",
    ).bind(assignment).fetch_one(&mut *tx).await?;
    if highest.is_some_and(|score| score > change.max_score) {
        return Err(AppError::Validation(
            "Thang điểm mới không được thấp hơn điểm đã chấm.".into(),
        ));
    }
    let selected = change.assignment_scope == AssignmentScope::Selected;
    let students =
        selected_students(&mut tx, class_id, selected, &change.student_public_ids).await?;
    if change.replace_prompt_files || !change.file_public_ids.is_empty() {
        let files = super::essays::homework_files(&mut tx, &auth, change.file_public_ids).await?;
        let mut saved = if change.replace_prompt_files {
            Vec::new()
        } else {
            sqlx::query_scalar::<_, Option<sqlx::types::Json<Vec<serde_json::Value>>>>(
                "SELECT attachments FROM assignments WHERE id = ?",
            )
            .bind(assignment)
            .fetch_one(&mut *tx)
            .await?
            .map(|files| files.0)
            .unwrap_or_default()
        };
        for file in files {
            let file = serde_json::to_value(file)
                .map_err(|_| AppError::Validation("Tệp đề bài không hợp lệ.".into()))?;
            if !saved
                .iter()
                .any(|item| item["teacher_file_public_id"] == file["teacher_file_public_id"])
            {
                saved.push(file);
            }
        }
        sqlx::query("UPDATE assignments SET attachments = ? WHERE id = ?")
            .bind(sqlx::types::Json(saved))
            .bind(assignment)
            .execute(&mut *tx)
            .await?;
    }
    sqlx::query("UPDATE assignments SET title = ?, description = ?, topic = ?, max_score = ?, submission_type = ?,
                 updated_at = NOW() WHERE id = ?")
        .bind(title).bind(change.description.as_deref()).bind(change.topic.as_deref()).bind(change.max_score)
        .bind(&change.submission_type).bind(assignment).execute(&mut *tx).await?;
    let scope = if selected { "selected" } else { "all" };
    sqlx::query("UPDATE assignment_publications SET open_at = ?, due_at = ?, allow_late = ?, allow_resubmit = ?,
                 assignment_scope = ?, updated_at = NOW() WHERE id = ?")
        .bind(change.open_at).bind(change.due_at).bind(change.allow_late).bind(change.allow_resubmit)
        .bind(scope).bind(id).execute(&mut *tx).await?;
    replace_recipients(&mut tx, id, &students).await?;
    tx.commit().await?;
    record_audit(
        &state.db,
        Some(auth.user_id),
        "ASSIGNMENT_UPDATE",
        Some("AssignmentPublication"),
        Some(id),
        json!({"assignment_scope": scope, "assigned_student_count": students.len()}),
        None,
        None,
    )
    .await;
    Ok(Json(ApiResponse::ok(())))
}

pub(super) async fn detach_homework(
    State(state): State<AppState>,
    auth: AuthContext,
    Path((class, publication)): Path<(String, String)>,
) -> AppResult<Json<ApiResponse<()>>> {
    let mut tx = state.db.begin().await?;
    let (id, _, class_id) = lock_homework(&mut tx, &auth, &class, &publication).await?;
    sqlx::query("DELETE FROM assignment_publications WHERE id = ? AND class_id = ?")
        .bind(id)
        .bind(class_id)
        .execute(&mut *tx)
        .await?;
    tx.commit().await?;
    record_audit(
        &state.db,
        Some(auth.user_id),
        "ASSIGNMENT_DETACH",
        Some("class"),
        Some(class_id),
        json!({"publication_public_id": publication}),
        None,
        None,
    )
    .await;
    Ok(Json(ApiResponse::ok(())))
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

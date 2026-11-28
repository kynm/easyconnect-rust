use crate::app::AppState;
use crate::error::{AppError, AppResult};
use crate::modules::auth::AuthContext;
use crate::security::audit::record_audit;
use crate::shared::{ApiResponse, is_valid_public_id, new_public_id};
use axum::extract::{DefaultBodyLimit, Path, State};
use axum::routing::{get, post};
use axum::{Json, Router};
use chrono::Utc;
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use serde_json::json;
use sqlx::FromRow;
use utoipa::ToSchema;
use validator::Validate;

mod essays;
pub(crate) mod file_validation;
mod files;
mod publications;
mod submission;

pub fn router() -> Router<AppState> {
    Router::new()
        .merge(essays::router())
        .route(
            "/api/v1/assignments/{publication_public_id}/submissions/upload",
            post(files::upload).layer(DefaultBodyLimit::max(52 * 1024 * 1024)),
        )
        .route(
            "/api/v1/submission-files/{public_id}/download",
            get(files::download),
        )
        .route(
            "/api/v1/assignments",
            get(list_assignments).post(create_assignment),
        )
        .route(
            "/api/v1/assignments/{public_id}",
            axum::routing::delete(delete_assignment).patch(update_draft_assignment),
        )
        .route(
            "/api/v1/assignments/{public_id}/publications",
            get(publications::list_publications).post(publications::publish),
        )
        .route(
            "/api/v1/learning/assignments",
            get(publications::list_student_assignments),
        )
        .route(
            "/api/v1/classes/{class}/assignments",
            get(publications::list_class_homework),
        )
        .route(
            "/api/v1/classes/{class}/assignments/{publication}",
            axum::routing::patch(publications::update_homework)
                .delete(publications::detach_homework),
        )
        .route(
            "/api/v1/assignment-publications/{public_id}/submissions",
            get(publications::list_submissions),
        )
        .route(
            "/api/v1/submissions/{publication_public_id}",
            post(submit_assignment),
        )
        .route(
            "/api/v1/submissions/{submission_public_id}/grade",
            post(grade_submission),
        )
        .route(
            "/api/v1/submissions/{submission_public_id}/retract",
            post(retract_submission),
        )
}

#[derive(Debug, Serialize, FromRow, ToSchema)]
pub struct AssignmentDto {
    pub public_id: String,
    pub title: String,
    pub description: Option<String>,
    pub topic: Option<String>,
    pub max_score: Decimal,
    pub submission_type: String,
    #[sqlx(rename = "type")]
    pub assignment_type: String,
}

#[utoipa::path(get, path = "/api/v1/assignments", responses((status = 200, body = ApiResponse<Vec<AssignmentDto>>)))]
pub async fn list_assignments(
    State(state): State<AppState>,
    auth: AuthContext,
) -> AppResult<Json<ApiResponse<Vec<AssignmentDto>>>> {
    let is_teacher = auth
        .active_workspace_role
        .as_deref()
        .unwrap_or("")
        .eq_ignore_ascii_case("teacher");

    let rows = if is_teacher {
        sqlx::query_as::<_, AssignmentDto>(
            "SELECT public_id, title, description, topic, max_score, submission_type, type
             FROM assignments
             WHERE owner_teacher_id = ?
               AND (? IS NULL OR workspace_id = ? OR workspace_id IS NULL)
             ORDER BY created_at DESC",
        )
        .bind(auth.user_id)
        .bind(auth.active_workspace_id)
        .bind(auth.active_workspace_id)
        .fetch_all(&state.db)
        .await?
    } else {
        // Return each assignment once, ordered by its latest publication visible to the student.
        sqlx::query_as::<_, AssignmentDto>(
            "SELECT a.public_id, a.title, a.description, a.topic, a.max_score, a.submission_type, a.type
             FROM assignments a
             JOIN (
                 SELECT ap.assignment_id, MAX(ap.created_at) AS latest_publication
                 FROM assignment_publications ap
                 JOIN class_members cm ON cm.class_id = ap.class_id AND cm.user_id = ? AND cm.role = 'STUDENT' AND cm.status = 'ACTIVE'
                 LEFT JOIN assignment_publication_students aps ON aps.assignment_publication_id = ap.id AND aps.student_id = ?
                 WHERE ap.status = 'PUBLISHED'
                   AND (ap.assignment_scope IS NULL OR ap.assignment_scope = 'all' OR aps.id IS NOT NULL)
                 GROUP BY ap.assignment_id
             ) visible ON visible.assignment_id = a.id
             ORDER BY visible.latest_publication DESC, a.public_id DESC",
        )
        .bind(auth.user_id)
        .bind(auth.user_id)
        .fetch_all(&state.db)
        .await?
    };

    Ok(Json(ApiResponse::ok(rows)))
}

#[derive(Debug, Deserialize, Validate, ToSchema)]
pub struct CreateAssignmentRequest {
    #[validate(length(min = 2, max = 200))]
    pub title: String,
    pub description: Option<String>,
    pub topic: Option<String>,
    pub max_score: Option<Decimal>,
    pub submission_type: Option<String>,
    /// "HOMEWORK" or "ESSAY"
    pub assignment_type: Option<String>,
    #[serde(default)]
    pub file_public_ids: Vec<String>,
}

#[utoipa::path(post, path = "/api/v1/assignments", request_body = CreateAssignmentRequest, responses((status = 200, body = ApiResponse<AssignmentDto>)))]
pub async fn create_assignment(
    State(state): State<AppState>,
    auth: AuthContext,
    Json(payload): Json<CreateAssignmentRequest>,
) -> AppResult<Json<ApiResponse<AssignmentDto>>> {
    auth.require_role("teacher")?;
    payload
        .validate()
        .map_err(|e| AppError::Validation(e.to_string()))?;

    let max_score = payload.max_score.unwrap_or_else(|| Decimal::new(1000, 2));
    let submission_type = payload
        .submission_type
        .as_deref()
        .unwrap_or("BOTH")
        .to_ascii_uppercase();
    let assignment_type = payload
        .assignment_type
        .as_deref()
        .unwrap_or("HOMEWORK")
        .to_ascii_uppercase();
    if assignment_type != "HOMEWORK" && assignment_type != "ESSAY" {
        return Err(AppError::Validation(
            "Loại bài tập chỉ hỗ trợ HOMEWORK hoặc ESSAY.".to_string(),
        ));
    }
    if assignment_type != "HOMEWORK" && !payload.file_public_ids.is_empty() {
        return Err(AppError::Validation(
            "Dùng biểu mẫu tự luận để tải tệp đề tự luận.".into(),
        ));
    }

    let mut tx = state.db.begin().await?;
    let files = essays::homework_files(&mut tx, &auth, payload.file_public_ids).await?;
    let public_id = new_public_id();
    sqlx::query(
        "INSERT INTO assignments (public_id, owner_teacher_id, workspace_id, title, description, topic, max_score, submission_type, type, attachments, created_at, updated_at)
         VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, NOW(), NOW())",
    )
    .bind(&public_id)
    .bind(auth.user_id)
    .bind(auth.active_workspace_id)
    .bind(payload.title.trim())
    .bind(payload.description.as_deref())
    .bind(payload.topic.as_deref())
    .bind(max_score)
    .bind(&submission_type)
    .bind(&assignment_type)
    .bind((!files.is_empty()).then_some(sqlx::types::Json(files)))
    .execute(&mut *tx)
    .await?;
    tx.commit().await?;

    Ok(Json(ApiResponse::ok(AssignmentDto {
        public_id,
        title: payload.title.trim().to_string(),
        description: payload.description,
        topic: payload.topic,
        max_score,
        submission_type,
        assignment_type,
    })))
}

async fn lock_draft_assignment(
    tx: &mut sqlx::MySqlConnection,
    auth: &AuthContext,
    public_id: &str,
) -> AppResult<u64> {
    auth.require_role("teacher")?;
    if !is_valid_public_id(public_id) {
        return Err(AppError::NotFound("Không tìm thấy bài tập.".to_string()));
    }

    // Lock the same assignment row as publication before checking whether the draft can change.
    let assign_id: Option<u64> = sqlx::query_scalar(
        "SELECT id FROM assignments WHERE public_id = ? AND owner_teacher_id = ?
         AND (workspace_id IS NULL OR workspace_id = ?) FOR UPDATE",
    )
    .bind(public_id)
    .bind(auth.user_id)
    .bind(auth.active_workspace_id)
    .fetch_optional(&mut *tx)
    .await?;

    let assign_id =
        assign_id.ok_or_else(|| AppError::NotFound("Không tìm thấy bài tập.".to_string()))?;

    let pub_count: i64 =
        sqlx::query_scalar("SELECT COUNT(*) FROM assignment_publications WHERE assignment_id = ?")
            .bind(assign_id)
            .fetch_one(&mut *tx)
            .await?;
    if pub_count > 0 {
        return Err(AppError::Conflict(
            "Bài tập đã được giao cho lớp nên không thể sửa hoặc xóa.".to_string(),
        ));
    }
    Ok(assign_id)
}

#[derive(Deserialize, Validate)]
struct UpdateDraftAssignmentRequest {
    #[validate(length(min = 3, max = 200))]
    title: String,
    #[validate(length(max = 20000))]
    description: Option<String>,
    max_score: Decimal,
}

async fn update_draft_assignment(
    State(state): State<AppState>,
    auth: AuthContext,
    Path(public_id): Path<String>,
    Json(mut payload): Json<UpdateDraftAssignmentRequest>,
) -> AppResult<Json<ApiResponse<AssignmentDto>>> {
    auth.require_role("teacher")?;
    payload.title = payload.title.trim().to_owned();
    payload
        .validate()
        .map_err(|e| AppError::Validation(e.to_string()))?;
    if payload.max_score < Decimal::ONE || payload.max_score > Decimal::from(100) {
        return Err(AppError::Validation(
            "Điểm tối đa phải từ 1 đến 100.".into(),
        ));
    }
    let mut tx = state.db.begin().await?;
    let assign_id = lock_draft_assignment(&mut tx, &auth, &public_id).await?;
    sqlx::query("UPDATE assignments SET title = ?, description = ?, max_score = ?, updated_at = NOW() WHERE id = ?")
        .bind(&payload.title)
        .bind(payload.description.as_deref())
        .bind(payload.max_score)
        .bind(assign_id)
        .execute(&mut *tx)
        .await?;
    let updated = sqlx::query_as::<_, AssignmentDto>(
        "SELECT public_id, title, description, topic, max_score, submission_type, type FROM assignments WHERE id = ?",
    )
    .bind(assign_id)
    .fetch_one(&mut *tx)
    .await?;
    tx.commit().await?;
    record_audit(
        &state.db,
        Some(auth.user_id),
        "ASSIGNMENT_UPDATE",
        Some("Assignment"),
        Some(assign_id),
        json!({ "public_id": public_id }),
        None,
        None,
    )
    .await;
    Ok(Json(ApiResponse::ok(updated)))
}

#[utoipa::path(delete, path = "/api/v1/assignments/{public_id}", responses((status = 200)))]
pub async fn delete_assignment(
    State(state): State<AppState>,
    auth: AuthContext,
    Path(public_id): Path<String>,
) -> AppResult<Json<ApiResponse<serde_json::Value>>> {
    let mut tx = state.db.begin().await?;
    let assign_id = lock_draft_assignment(&mut tx, &auth, &public_id).await?;
    sqlx::query("DELETE FROM assignments WHERE id = ?")
        .bind(assign_id)
        .execute(&mut *tx)
        .await?;
    tx.commit().await?;

    record_audit(
        &state.db,
        Some(auth.user_id),
        "ASSIGNMENT_DELETE",
        Some("Assignment"),
        Some(assign_id),
        json!({ "public_id": public_id }),
        None,
        None,
    )
    .await;

    Ok(Json(ApiResponse::ok(json!({ "deleted": true }))))
}

#[derive(Debug, Deserialize, Validate, ToSchema)]
pub struct SubmitAssignmentRequest {
    #[validate(length(min = 1, max = 50000))]
    pub content: String,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct SubmissionDto {
    pub public_id: String,
    pub status: String,
    pub score: Option<Decimal>,
    pub feedback: Option<String>,
}

#[utoipa::path(post, path = "/api/v1/submissions/{publication_public_id}", request_body = SubmitAssignmentRequest, responses((status = 200, body = ApiResponse<SubmissionDto>)))]
pub async fn submit_assignment(
    State(state): State<AppState>,
    auth: AuthContext,
    Path(publication_public_id): Path<String>,
    Json(payload): Json<SubmitAssignmentRequest>,
) -> AppResult<Json<ApiResponse<SubmissionDto>>> {
    auth.require_role("student")?;
    if !is_valid_public_id(&publication_public_id) {
        return Err(AppError::NotFound(
            "Không tìm thấy bài tập được giao.".to_string(),
        ));
    }
    payload
        .validate()
        .map_err(|e| AppError::Validation(e.to_string()))?;

    let content = payload.content.trim();
    if content.is_empty() {
        return Err(AppError::Validation(
            "Vui lòng nhập nội dung bài làm.".into(),
        ));
    }

    let received_at = Utc::now();
    let mut tx = state.db.begin().await?;
    let publication =
        submission::lock_publication(&mut tx, &publication_public_id, auth.user_id).await?;
    if !publication.accepts_text() {
        return Err(AppError::Validation("Bài tập này yêu cầu nộp tệp.".into()));
    }
    let status = publication.status_when_submitted(received_at)?;
    let previous = submission::lock_existing(&mut tx, publication.id, auth.user_id).await?;
    publication.require_resubmission_allowed(previous.as_ref())?;
    let (_, sub_pub) = submission::save(
        &mut tx,
        publication.id,
        auth.user_id,
        previous.as_ref(),
        content,
        status,
        received_at,
    )
    .await?;

    tx.commit().await?;

    Ok(Json(ApiResponse::ok(SubmissionDto {
        public_id: sub_pub,
        status: status.to_string(),
        score: None,
        feedback: None,
    })))
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct GradeSubmissionRequest {
    pub score: Decimal,
    pub feedback: Option<String>,
    /// For ESSAY assessments: false saves private draft, true publishes to student (EC-ESSAY-001)
    pub publish: Option<bool>,
}

#[utoipa::path(post, path = "/api/v1/submissions/{submission_public_id}/grade", request_body = GradeSubmissionRequest, responses((status = 200, body = ApiResponse<SubmissionDto>)))]
pub async fn grade_submission(
    State(state): State<AppState>,
    auth: AuthContext,
    Path(submission_public_id): Path<String>,
    Json(payload): Json<GradeSubmissionRequest>,
) -> AppResult<Json<ApiResponse<SubmissionDto>>> {
    auth.require_role("teacher")?;
    if !is_valid_public_id(&submission_public_id) {
        return Err(AppError::NotFound("Không tìm thấy bài nộp.".to_string()));
    }

    let mut tx = state.db.begin().await?;

    #[derive(FromRow)]
    struct SubGradeRow {
        id: u64,
        class_id: u64,
        max_score: Decimal,
        assignment_type: String,
    }

    let row = sqlx::query_as::<_, SubGradeRow>(
        "SELECT s.id, ap.class_id, a.max_score, a.type AS assignment_type
         FROM submissions s
         JOIN assignment_publications ap ON ap.id = s.assignment_publication_id
         JOIN assignments a ON a.id = ap.assignment_id
         WHERE s.public_id = ? AND s.deleted_at IS NULL FOR UPDATE",
    )
    .bind(&submission_public_id)
    .fetch_optional(&mut *tx)
    .await?
    .ok_or_else(|| AppError::NotFound("Không tìm thấy bài nộp.".to_string()))?;

    // EC-CLASS-ASSESSMENT-001: Active class teaching staff (OWNER/TEACHER/ASSISTANT)
    let allowed: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM classes c
         LEFT JOIN class_members cm ON cm.class_id = c.id AND cm.user_id = ? AND cm.status = 'ACTIVE' AND cm.role IN ('OWNER','TEACHER','ASSISTANT')
         WHERE c.id = ? AND (c.owner_teacher_id = ? OR cm.id IS NOT NULL)",
    )
    .bind(auth.user_id)
    .bind(row.class_id)
    .bind(auth.user_id)
    .fetch_one(&mut *tx)
    .await?;
    if allowed == 0 {
        return Err(AppError::Forbidden(
            "Bạn không có quyền chấm bài của lớp này.".to_string(),
        ));
    }
    if row.assignment_type == "ESSAY" {
        return Err(AppError::Validation(
            "Bài tự luận cần lưu nháp và công bố qua màn hình tự luận.".into(),
        ));
    }

    if payload.score < Decimal::ZERO || payload.score > row.max_score {
        return Err(AppError::Validation(format!(
            "Điểm số phải nằm trong khoảng 0 đến {}.",
            row.max_score
        )));
    }

    let publish = payload.publish.unwrap_or(true);
    if publish {
        sqlx::query(
            "UPDATE submissions
             SET score = ?, feedback = ?, draft_score = ?, draft_feedback = ?, status = 'GRADED',
                 graded_by = ?, graded_at = NOW(), result_published_at = NOW(), updated_at = NOW()
             WHERE id = ?",
        )
        .bind(payload.score)
        .bind(payload.feedback.as_deref())
        .bind(payload.score)
        .bind(payload.feedback.as_deref())
        .bind(auth.user_id)
        .bind(row.id)
        .execute(&mut *tx)
        .await?;
    } else {
        sqlx::query(
            "UPDATE submissions
             SET draft_score = ?, draft_feedback = ?, graded_by = ?, updated_at = NOW()
             WHERE id = ?",
        )
        .bind(payload.score)
        .bind(payload.feedback.as_deref())
        .bind(auth.user_id)
        .bind(row.id)
        .execute(&mut *tx)
        .await?;
    }

    tx.commit().await?;

    Ok(Json(ApiResponse::ok(SubmissionDto {
        public_id: submission_public_id,
        status: if publish { "GRADED" } else { "DRAFT_GRADED" }.to_string(),
        score: Some(payload.score),
        feedback: payload.feedback,
    })))
}

#[utoipa::path(post, path = "/api/v1/submissions/{submission_public_id}/retract", responses((status = 200)))]
pub async fn retract_submission(
    State(state): State<AppState>,
    auth: AuthContext,
    Path(submission_public_id): Path<String>,
) -> AppResult<Json<ApiResponse<serde_json::Value>>> {
    auth.require_role("teacher")?;
    if !is_valid_public_id(&submission_public_id) {
        return Err(AppError::NotFound("Không tìm thấy bài nộp.".to_string()));
    }

    // EC-ASSIGN-RETRACT-001: Only ungraded, score-free submissions may be retracted
    let mut tx = state.db.begin().await?;

    #[derive(FromRow)]
    struct RetractRow {
        id: u64,
        class_id: u64,
        score: Option<Decimal>,
        draft_score: Option<Decimal>,
        content: Option<String>,
        retraction_history: Option<sqlx::types::Json<serde_json::Value>>,
    }

    let row = sqlx::query_as::<_, RetractRow>(
        "SELECT s.id, ap.class_id, s.score, s.draft_score, s.content, s.retraction_history
         FROM submissions s
         JOIN assignment_publications ap ON ap.id = s.assignment_publication_id
         WHERE s.public_id = ? AND s.deleted_at IS NULL FOR UPDATE",
    )
    .bind(&submission_public_id)
    .fetch_optional(&mut *tx)
    .await?
    .ok_or_else(|| AppError::NotFound("Không tìm thấy bài nộp.".to_string()))?;

    let allowed: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM classes c
         LEFT JOIN class_members cm ON cm.class_id = c.id AND cm.user_id = ? AND cm.status = 'ACTIVE' AND cm.role IN ('OWNER','TEACHER','ASSISTANT')
         WHERE c.id = ? AND (c.owner_teacher_id = ? OR cm.id IS NOT NULL)",
    )
    .bind(auth.user_id)
    .bind(row.class_id)
    .bind(auth.user_id)
    .fetch_one(&mut *tx)
    .await?;
    if allowed == 0 {
        return Err(AppError::Forbidden(
            "Bạn không có quyền gỡ bài nộp của lớp này.".to_string(),
        ));
    }

    if row.score.is_some() || row.draft_score.is_some() {
        return Err(AppError::Conflict(
            "Không thể gỡ bài nộp đã được chấm điểm.".to_string(),
        ));
    }

    let mut history = match row.retraction_history.map(|j| j.0) {
        Some(serde_json::Value::Array(arr)) => arr,
        _ => Vec::new(),
    };
    history.push(json!({
        "retracted_by_public_id": auth.public_id,
        "retracted_at": Utc::now().to_rfc3339(),
        "content_length": row.content.as_deref().map(str::len).unwrap_or(0)
    }));

    sqlx::query(
        "UPDATE submissions SET deleted_at = NOW(), retraction_history = ?, updated_at = NOW() WHERE id = ?",
    )
    .bind(sqlx::types::Json(serde_json::Value::Array(history)))
    .bind(row.id)
    .execute(&mut *tx)
    .await?;
    sqlx::query("UPDATE submission_files SET archived_at = NOW() WHERE submission_id = ? AND archived_at IS NULL")
        .bind(row.id)
        .execute(&mut *tx)
        .await?;
    tx.commit().await?;

    Ok(Json(ApiResponse::ok(json!({ "retracted": true }))))
}

use crate::app::AppState;
use crate::error::{AppError, AppResult};
use crate::modules::auth::AuthContext;
use crate::security::audit::record_audit;
use crate::shared::{ApiResponse, is_valid_public_id, new_public_id};
use axum::extract::{Path, State};
use axum::routing::{get, post};
use axum::{Json, Router};
use chrono::Utc;
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use serde_json::json;
use sqlx::FromRow;
use utoipa::ToSchema;
use validator::Validate;

mod publications;

pub fn router() -> Router<AppState> {
    Router::new()
        .route(
            "/api/v1/assignments",
            get(list_assignments).post(create_assignment),
        )
        .route(
            "/api/v1/assignments/{public_id}",
            axum::routing::delete(delete_assignment),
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

    let public_id = new_public_id();
    sqlx::query(
        "INSERT INTO assignments (public_id, owner_teacher_id, workspace_id, title, description, topic, max_score, submission_type, type, created_at, updated_at)
         VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, NOW(), NOW())",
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
    .execute(&state.db)
    .await?;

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

#[utoipa::path(delete, path = "/api/v1/assignments/{public_id}", responses((status = 200)))]
pub async fn delete_assignment(
    State(state): State<AppState>,
    auth: AuthContext,
    Path(public_id): Path<String>,
) -> AppResult<Json<ApiResponse<serde_json::Value>>> {
    auth.require_role("teacher")?;
    if !is_valid_public_id(&public_id) {
        return Err(AppError::NotFound("Không tìm thấy bài tập.".to_string()));
    }

    // EC-ASSIGN-002: Can only delete unpublished original assignment under transaction lock
    let mut tx = state.db.begin().await?;
    let assign_id: Option<u64> = sqlx::query_scalar(
        "SELECT id FROM assignments WHERE public_id = ? AND owner_teacher_id = ? FOR UPDATE",
    )
    .bind(&public_id)
    .bind(auth.user_id)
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

    let mut tx = state.db.begin().await?;

    #[derive(FromRow)]
    struct PubRow {
        id: u64,
        class_id: u64,
        open_at: Option<chrono::DateTime<Utc>>,
        due_at: Option<chrono::DateTime<Utc>>,
        allow_late: i8,
        allow_resubmit: i8,
        assignment_scope: String,
        status: String,
        assignment_type: String,
        submission_type: String,
    }

    // Lock publication row first (EC-ASSIGN-FILE-001)
    let pub_row = sqlx::query_as::<_, PubRow>(
        "SELECT ap.id, ap.class_id, ap.open_at, ap.due_at, ap.allow_late, ap.allow_resubmit,
                ap.assignment_scope, ap.status, a.type AS assignment_type, a.submission_type
         FROM assignment_publications ap JOIN assignments a ON a.id = ap.assignment_id
         WHERE ap.public_id = ? FOR UPDATE OF ap",
    )
    .bind(&publication_public_id)
    .fetch_optional(&mut *tx)
    .await?
    .ok_or_else(|| AppError::NotFound("Không tìm thấy bài tập được giao.".to_string()))?;

    if !pub_row.status.eq_ignore_ascii_case("PUBLISHED") {
        return Err(AppError::Forbidden(
            "Bài tập hiện không mở nộp.".to_string(),
        ));
    }

    let is_member: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM class_members
         WHERE class_id = ? AND user_id = ? AND role = 'STUDENT' AND status = 'ACTIVE'",
    )
    .bind(pub_row.class_id)
    .bind(auth.user_id)
    .fetch_one(&mut *tx)
    .await?;
    if is_member == 0 {
        return Err(AppError::Forbidden(
            "Bạn không thuộc lớp học này.".to_string(),
        ));
    }

    if pub_row.assignment_scope.eq_ignore_ascii_case("selected") {
        let assigned: i64 = sqlx::query_scalar(
            "SELECT COUNT(*) FROM assignment_publication_students
             WHERE assignment_publication_id = ? AND student_id = ?",
        )
        .bind(pub_row.id)
        .bind(auth.user_id)
        .fetch_one(&mut *tx)
        .await?;
        if assigned == 0 {
            return Err(AppError::NotFound(
                "Không tìm thấy bài tập được giao.".to_string(),
            ));
        }
    }

    if pub_row.assignment_type == "ESSAY" || pub_row.submission_type == "FILE" {
        return Err(AppError::Validation("Bài tập này yêu cầu nộp tệp.".into()));
    }

    // Authoritative server deadline check (EC-ASSIGN-001)
    let now = Utc::now();
    if pub_row.open_at.is_some_and(|opens| now < opens) {
        return Err(AppError::Forbidden("Bài tập chưa mở nộp.".into()));
    }
    let is_late = pub_row.due_at.is_some_and(|due| now > due);
    if is_late && pub_row.allow_late == 0 {
        return Err(AppError::Forbidden("Đã quá hạn nộp bài.".to_string()));
    }
    let status = if is_late { "LATE" } else { "SUBMITTED" };

    #[derive(FromRow)]
    struct ExistingSub {
        id: u64,
        public_id: String,
        score: Option<Decimal>,
        draft_score: Option<Decimal>,
        deleted_at: Option<chrono::DateTime<Utc>>,
    }

    let existing = sqlx::query_as::<_, ExistingSub>(
        "SELECT id, public_id, score, draft_score, deleted_at
         FROM submissions
         WHERE assignment_publication_id = ? AND student_id = ? FOR UPDATE",
    )
    .bind(pub_row.id)
    .bind(auth.user_id)
    .fetch_optional(&mut *tx)
    .await?;

    let sub_pub = if let Some(sub) = existing {
        if sub.score.is_some() || sub.draft_score.is_some() {
            return Err(AppError::Forbidden(
                "Bài làm đã được chấm điểm nên không thể nộp lại.".to_string(),
            ));
        }
        // Retracted submission (deleted_at IS NOT NULL) allows resubmission even if allow_resubmit=0 (EC-ASSIGN-RETRACT-001)
        if sub.deleted_at.is_none() && pub_row.allow_resubmit == 0 {
            return Err(AppError::Forbidden(
                "Bài tập này không cho phép nộp lại.".to_string(),
            ));
        }

        sqlx::query(
            "UPDATE submissions SET content = ?, status = ?, submitted_at = NOW(), deleted_at = NULL, updated_at = NOW()
             WHERE id = ?",
        )
        .bind(content)
        .bind(status)
        .bind(sub.id)
        .execute(&mut *tx)
        .await?;
        sub.public_id
    } else {
        let new_pub = new_public_id();
        sqlx::query(
            "INSERT INTO submissions (public_id, assignment_publication_id, student_id, content, status, submitted_at, created_at, updated_at)
             VALUES (?, ?, ?, ?, ?, NOW(), NOW(), NOW())",
        )
        .bind(&new_pub)
        .bind(pub_row.id)
        .bind(auth.user_id)
        .bind(content)
        .bind(status)
        .execute(&mut *tx)
        .await?;
        new_pub
    };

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
    }

    let row = sqlx::query_as::<_, SubGradeRow>(
        "SELECT s.id, ap.class_id, a.max_score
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
    tx.commit().await?;

    Ok(Json(ApiResponse::ok(json!({ "retracted": true }))))
}

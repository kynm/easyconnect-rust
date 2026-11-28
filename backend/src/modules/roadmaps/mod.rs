use crate::app::AppState;
use crate::error::{AppError, AppResult};
use crate::modules::auth::AuthContext;
use crate::shared::{ApiResponse, PaginatedResponse, is_valid_public_id, new_public_id};
use axum::extract::{Path, Query, State};
use axum::routing::{get, post};
use axum::{Json, Router};
use chrono::{Datelike, Duration, NaiveDate, Utc};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use serde_json::json;
use sqlx::{FromRow, MySqlConnection};
use std::collections::HashSet;
use utoipa::ToSchema;
use validator::Validate;

mod gradebook;
mod matrix;
mod phases;
mod sub_items;

pub fn router() -> Router<AppState> {
    Router::new()
        .merge(phases::router())
        .merge(sub_items::router())
        .merge(matrix::router())
        .route("/api/v1/schedules", get(student_weekly_schedules))
        .route(
            "/api/v1/classes/{class_public_id}/roadmap",
            get(list_roadmap_phases).post(create_roadmap_phase),
        )
        .route(
            "/api/v1/classes/{class_public_id}/roadmap/my-progress",
            get(student_my_roadmap_progress),
        )
        .route(
            "/api/v1/classes/{class_public_id}/roadmap/sub-items/{sub_item_public_id}/evaluate",
            post(evaluate_sub_item),
        )
        .route(
            "/api/v1/classes/{class}/roadmap/sub-items/{item}/evaluate-batch",
            post(evaluate_batch),
        )
        .route(
            "/api/v1/classes/{class_public_id}/gradebook",
            get(class_gradebook),
        )
        .route(
            "/api/v1/classes/{class_public_id}/gradebook/details",
            get(gradebook::details),
        )
}

#[derive(Debug, Deserialize)]
pub struct WeekQuery {
    pub week_start: Option<NaiveDate>,
}

#[derive(Debug, Serialize, FromRow, ToSchema)]
pub struct ScheduleItemDto {
    pub public_id: String,
    pub class_public_id: String,
    pub class_name: String,
    pub day_of_week: i8,
    pub start_time: String,
    pub end_time: String,
    pub room: Option<String>,
    pub note: Option<String>,
    pub specific_date: Option<NaiveDate>,
    #[sqlx(rename = "type")]
    pub schedule_type: String,
}

/// Week-bounded student schedule query (preserves 2026-11-13 StudentScheduleService SQL optimization).
#[utoipa::path(get, path = "/api/v1/schedules", responses((status = 200, body = ApiResponse<Vec<ScheduleItemDto>>)))]
pub async fn student_weekly_schedules(
    State(state): State<AppState>,
    auth: AuthContext,
    Query(query): Query<WeekQuery>,
) -> AppResult<Json<ApiResponse<Vec<ScheduleItemDto>>>> {
    let today = Utc::now().date_naive();
    let days_from_mon = i64::from(today.weekday().num_days_from_monday());
    let week_start = query
        .week_start
        .unwrap_or_else(|| today - Duration::days(days_from_mon));
    let next_week_start = week_start + Duration::days(7);

    let rows = sqlx::query_as::<_, ScheduleItemDto>(
        "SELECT cs.public_id, c.public_id AS class_public_id, c.name AS class_name,
                cs.day_of_week, TIME_FORMAT(cs.start_time, '%H:%i') AS start_time,
                TIME_FORMAT(cs.end_time, '%H:%i') AS end_time,
                cs.room, cs.note, cs.specific_date, cs.type
         FROM class_schedules cs
         JOIN classes c ON c.id = cs.class_id AND c.status = 'ACTIVE'
         JOIN class_members cm ON cm.class_id = c.id AND cm.user_id = ? AND cm.role = 'STUDENT' AND cm.status = 'ACTIVE'
         WHERE cs.status = 'ACTIVE'
           AND (cs.specific_date IS NULL OR (cs.specific_date >= ? AND cs.specific_date < ?))
         ORDER BY cs.day_of_week ASC, cs.start_time ASC",
    )
    .bind(auth.user_id)
    .bind(week_start)
    .bind(next_week_start)
    .fetch_all(&state.db)
    .await?;

    Ok(Json(ApiResponse::ok(rows)))
}

#[derive(Debug, Serialize, FromRow, ToSchema)]
pub struct RoadmapPhaseDto {
    pub public_id: String,
    pub title: String,
    pub expected_completion_date: Option<NaiveDate>,
    pub is_completed: bool,
    pub sort_order: i32,
    pub note: Option<String>,
}

/// Public-safe phase list (never leaks classmates' evaluations — preserves 2026-11-06 privacy fix).
#[utoipa::path(get, path = "/api/v1/classes/{class_public_id}/roadmap", responses((status = 200, body = ApiResponse<Vec<RoadmapPhaseDto>>)))]
pub async fn list_roadmap_phases(
    State(state): State<AppState>,
    auth: AuthContext,
    Path(class_public_id): Path<String>,
) -> AppResult<Json<ApiResponse<Vec<RoadmapPhaseDto>>>> {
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
        AppError::Forbidden("Bạn không có quyền xem lộ trình lớp này.".to_string())
    })?;

    let phases = sqlx::query_as::<_, RoadmapPhaseDto>(
        "SELECT public_id, title, expected_completion_date, (is_completed != 0) AS is_completed, sort_order, note
         FROM class_roadmaps
         WHERE class_id = ?
         ORDER BY sort_order ASC, id ASC",
    )
    .bind(class_id)
    .fetch_all(&state.db)
    .await?;

    Ok(Json(ApiResponse::ok(phases)))
}

#[derive(Debug, Deserialize, Validate, ToSchema)]
pub struct CreatePhaseRequest {
    #[validate(length(min = 2, max = 255))]
    pub title: String,
    pub expected_completion_date: Option<NaiveDate>,
    pub note: Option<String>,
}

#[utoipa::path(post, path = "/api/v1/classes/{class_public_id}/roadmap", request_body = CreatePhaseRequest, responses((status = 200, body = ApiResponse<RoadmapPhaseDto>)))]
pub async fn create_roadmap_phase(
    State(state): State<AppState>,
    auth: AuthContext,
    Path(class_public_id): Path<String>,
    Json(payload): Json<CreatePhaseRequest>,
) -> AppResult<Json<ApiResponse<RoadmapPhaseDto>>> {
    auth.require_role("teacher")?;
    if !is_valid_public_id(&class_public_id) {
        return Err(AppError::NotFound("Không tìm thấy lớp học.".to_string()));
    }
    payload
        .validate()
        .map_err(|e| AppError::Validation(e.to_string()))?;

    let mut tx = state.db.begin().await?;
    let class_id = phases::lock_staff_class(&mut tx, &auth, &class_public_id).await?;
    let next_order: i32 = sqlx::query_scalar(
        "SELECT COALESCE(MAX(sort_order), 0) + 1 FROM class_roadmaps WHERE class_id = ?",
    )
    .bind(class_id)
    .fetch_one(&mut *tx)
    .await?;

    let public_id = new_public_id();
    sqlx::query(
        "INSERT INTO class_roadmaps (public_id, class_id, title, expected_completion_date, is_completed, sort_order, note, created_by, created_at, updated_at)
         VALUES (?, ?, ?, ?, 0, ?, ?, ?, NOW(), NOW())",
    )
    .bind(&public_id)
    .bind(class_id)
    .bind(payload.title.trim())
    .bind(payload.expected_completion_date)
    .bind(next_order)
    .bind(payload.note.as_deref())
    .bind(auth.user_id)
    .execute(&mut *tx)
    .await?;
    tx.commit().await?;

    Ok(Json(ApiResponse::ok(RoadmapPhaseDto {
        public_id,
        title: payload.title.trim().to_string(),
        expected_completion_date: payload.expected_completion_date,
        is_completed: false,
        sort_order: next_order,
        note: payload.note,
    })))
}

#[derive(Debug, Serialize, ToSchema)]
pub struct StudentRoadmapProgressDto {
    pub assigned_count: i64,
    pub achieved_count: i64,
    pub progress_percent: u8,
}

/// Student personal roadmap progress (EC-ROADMAP-002: strictly scoped to auth.user_id).
#[utoipa::path(get, path = "/api/v1/classes/{class_public_id}/roadmap/my-progress", responses((status = 200, body = ApiResponse<StudentRoadmapProgressDto>)))]
pub async fn student_my_roadmap_progress(
    State(state): State<AppState>,
    auth: AuthContext,
    Path(class_public_id): Path<String>,
) -> AppResult<Json<ApiResponse<StudentRoadmapProgressDto>>> {
    if !is_valid_public_id(&class_public_id) {
        return Err(AppError::NotFound("Không tìm thấy lớp học.".to_string()));
    }

    let class_id: Option<u64> = sqlx::query_scalar(
        "SELECT c.id FROM classes c
         JOIN class_members cm ON cm.class_id = c.id AND cm.user_id = ? AND cm.role = 'STUDENT' AND cm.status = 'ACTIVE'
         WHERE c.public_id = ? LIMIT 1",
    )
    .bind(auth.user_id)
    .bind(&class_public_id)
    .fetch_optional(&state.db)
    .await?;

    let class_id = class_id.ok_or_else(|| {
        AppError::Forbidden("Bạn không phải học sinh đang hoạt động của lớp này.".to_string())
    })?;

    let assigned_count: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM roadmap_sub_item_students s
         JOIN class_roadmap_sub_items i ON i.id = s.sub_item_id AND i.class_id = s.class_id AND i.is_active = 1
         WHERE s.class_id = ? AND s.student_id = ? AND s.is_exempted = 0",
    )
    .bind(class_id)
    .bind(auth.user_id)
    .fetch_one(&state.db)
    .await?;

    let achieved_count: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM roadmap_sub_item_evaluations e
         JOIN roadmap_sub_item_students s ON s.sub_item_id = e.sub_item_id AND s.class_id = e.class_id AND s.student_id = e.student_id AND s.is_exempted = 0
         JOIN class_roadmap_sub_items i ON i.id = s.sub_item_id AND i.class_id = s.class_id AND i.is_active = 1
         WHERE e.class_id = ? AND e.student_id = ? AND e.is_published = 1
           AND e.status IN ('ACHIEVED', 'EXCELLENT', 'COMPLETED')",
    )
    .bind(class_id)
    .bind(auth.user_id)
    .fetch_one(&state.db)
    .await?;

    let progress_percent = if assigned_count > 0 {
        ((achieved_count * 100 + assigned_count / 2) / assigned_count).clamp(0, 100) as u8
    } else {
        0
    };

    Ok(Json(ApiResponse::ok(StudentRoadmapProgressDto {
        assigned_count,
        achieved_count,
        progress_percent,
    })))
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct EvaluateSubItemRequest {
    #[serde(alias = "public_id")]
    pub student_public_id: String,
    pub status: String,
    pub score: Option<Decimal>,
    pub feedback: Option<String>,
    pub is_published: Option<bool>,
    pub overwrite_custom: Option<bool>,
    pub change_reason: Option<String>,
}

/// EC-ROADMAP-003: Evaluates an assigned ACTIVE student and appends an immutable `roadmap_evaluation_logs` entry.
#[utoipa::path(post, path = "/api/v1/classes/{class_public_id}/roadmap/sub-items/{sub_item_public_id}/evaluate", request_body = EvaluateSubItemRequest, responses((status = 200)))]
pub async fn evaluate_sub_item(
    State(state): State<AppState>,
    auth: AuthContext,
    Path((class_public_id, sub_item_public_id)): Path<(String, String)>,
    Json(payload): Json<EvaluateSubItemRequest>,
) -> AppResult<Json<ApiResponse<serde_json::Value>>> {
    auth.require_role("teacher")?;
    if !is_valid_public_id(&class_public_id)
        || !is_valid_public_id(&sub_item_public_id)
        || !is_valid_public_id(&payload.student_public_id)
    {
        return Err(AppError::Validation(
            "Mã định danh ULID không hợp lệ.".to_string(),
        ));
    }

    let mut tx = state.db.begin().await?;
    let class_id = phases::lock_staff_class(&mut tx, &auth, &class_public_id).await?;
    let item = evaluation_item(&mut tx, class_id, &sub_item_public_id).await?;
    let status = save_evaluation(&mut tx, class_id, item, auth.user_id, payload, false).await?;
    tx.commit().await?;
    Ok(Json(ApiResponse::ok(
        json!({"evaluated":true, "status":status}),
    )))
}

#[derive(Deserialize)]
struct BatchEvaluations {
    evaluations: Vec<EvaluateSubItemRequest>,
    #[serde(default)]
    overwrite_custom: bool,
}

async fn evaluate_batch(
    State(state): State<AppState>,
    auth: AuthContext,
    Path((class, item)): Path<(String, String)>,
    Json(mut payload): Json<BatchEvaluations>,
) -> AppResult<Json<ApiResponse<serde_json::Value>>> {
    let mut tx = state.db.begin().await?;
    let class_id = phases::lock_staff_class(&mut tx, &auth, &class).await?;
    let item = evaluation_item(&mut tx, class_id, &item).await?;
    let mut ids = HashSet::new();
    if payload.evaluations.is_empty()
        || payload
            .evaluations
            .iter()
            .any(|row| !ids.insert(&row.student_public_id))
    {
        return Err(AppError::Validation(
            "Chọn ít nhất một học sinh và mỗi học sinh chỉ được đánh giá một lần.".into(),
        ));
    }
    let count = payload.evaluations.len();
    payload
        .evaluations
        .sort_by(|left, right| left.student_public_id.cmp(&right.student_public_id));
    for mut row in payload.evaluations {
        row.is_published = Some(true);
        row.overwrite_custom = Some(payload.overwrite_custom);
        row.change_reason = Some("Đánh giá hàng loạt".into());
        save_evaluation(&mut tx, class_id, item, auth.user_id, row, true).await?;
    }
    tx.commit().await?;
    Ok(Json(ApiResponse::ok(json!({"evaluated_count":count}))))
}

async fn evaluation_item(conn: &mut MySqlConnection, class: u64, item: &str) -> AppResult<u64> {
    let missing = || AppError::NotFound("Không tìm thấy mục lộ trình.".into());
    if !is_valid_public_id(item) {
        return Err(missing());
    }
    sqlx::query_scalar("SELECT id FROM class_roadmap_sub_items WHERE public_id = ? AND class_id = ? AND is_active = 1 FOR UPDATE")
        .bind(item).bind(class).fetch_optional(conn).await?.ok_or_else(missing)
}

async fn save_evaluation(
    conn: &mut MySqlConnection,
    class_id: u64,
    sub_item_id: u64,
    teacher: u64,
    payload: EvaluateSubItemRequest,
    bulk: bool,
) -> AppResult<String> {
    let status_upper = payload.status.trim().to_ascii_uppercase();
    let score_max = if bulk {
        Decimal::new(100, 0)
    } else {
        Decimal::new(99_999, 2)
    };
    if !is_valid_public_id(&payload.student_public_id)
        || !matches!(
            status_upper.as_str(),
            "NOT_ASSESSED" | "ACHIEVED" | "EXCELLENT" | "NEEDS_PRACTICE" | "EXEMPTED" | "COMPLETED"
        )
        || payload.score.is_some_and(|score| {
            score < Decimal::ZERO || score > score_max || score.normalize().scale() > 2
        })
        || (bulk && status_upper == "COMPLETED")
        || payload
            .feedback
            .as_ref()
            .is_some_and(|value| value.chars().count() > 2000)
        || payload
            .change_reason
            .as_ref()
            .is_some_and(|value| value.chars().count() > 255)
    {
        return Err(AppError::Validation(
            "Kiểm tra trạng thái, điểm và nội dung đánh giá.".into(),
        ));
    }
    let student_id: u64 = sqlx::query_scalar(
        "SELECT u.id FROM users u
         JOIN class_members cm ON cm.user_id = u.id AND cm.class_id = ? AND cm.role = 'STUDENT' AND cm.status = 'ACTIVE'
         JOIN roadmap_sub_item_students s ON s.sub_item_id = ? AND s.class_id = cm.class_id AND s.student_id = u.id
         WHERE u.public_id = ? LIMIT 1 FOR UPDATE",
    )
    .bind(class_id)
    .bind(sub_item_id)
    .bind(&payload.student_public_id)
    .fetch_optional(&mut *conn)
    .await?
    .ok_or_else(|| AppError::Forbidden("Mục chưa được giao cho học sinh đang hoạt động trong lớp này.".to_string()))?;

    #[derive(FromRow)]
    struct ExistingEval {
        id: u64,
        score: Option<Decimal>,
        feedback: Option<String>,
    }

    let existing = sqlx::query_as::<_, ExistingEval>(
        "SELECT id, score, feedback FROM roadmap_sub_item_evaluations
         WHERE sub_item_id = ? AND student_id = ? FOR UPDATE",
    )
    .bind(sub_item_id)
    .bind(student_id)
    .fetch_optional(&mut *conn)
    .await?;

    let is_pub = i8::from(payload.is_published.unwrap_or(true));
    let overwrite = payload.overwrite_custom.unwrap_or(false);
    let assessed = !bulk || status_upper != "NOT_ASSESSED";

    let (eval_id, final_score, final_feedback) = if let Some(ev) = existing {
        let next_score = if overwrite || ev.score.is_none() {
            payload.score
        } else {
            ev.score
        };
        let next_feedback = if overwrite || ev.feedback.is_none() {
            payload.feedback.clone()
        } else {
            ev.feedback
        };
        sqlx::query(
            "UPDATE roadmap_sub_item_evaluations
             SET status = ?, score = ?, feedback = ?, is_published = ?, evaluated_at = IF(?, NOW(), NULL), evaluated_by = ?, updated_at = NOW()
             WHERE id = ?",
        )
        .bind(&status_upper)
        .bind(next_score)
        .bind(next_feedback.as_deref())
        .bind(is_pub)
        .bind(assessed)
        .bind(assessed.then_some(teacher))
        .bind(ev.id)
        .execute(&mut *conn)
        .await?;
        (ev.id, next_score, next_feedback)
    } else {
        let eval_pub = new_public_id();
        let res = sqlx::query(
            "INSERT INTO roadmap_sub_item_evaluations (public_id, class_id, sub_item_id, student_id, status, score, feedback, evaluated_at, evaluated_by, is_published, created_at, updated_at)
             VALUES (?, ?, ?, ?, ?, ?, ?, IF(?, NOW(), NULL), ?, ?, NOW(), NOW())",
        )
        .bind(&eval_pub)
        .bind(class_id)
        .bind(sub_item_id)
        .bind(student_id)
        .bind(&status_upper)
        .bind(payload.score)
        .bind(payload.feedback.as_deref())
        .bind(assessed)
        .bind(assessed.then_some(teacher))
        .bind(is_pub)
        .execute(&mut *conn)
        .await?;
        (
            res.last_insert_id(),
            payload.score,
            payload.feedback.clone(),
        )
    };

    // Immutable history log (EC-ROADMAP-003)
    if assessed {
        sqlx::query(
        "INSERT INTO roadmap_evaluation_logs (evaluation_id, sub_item_id, student_id, status, score, feedback, evaluated_by, evaluated_at, change_reason, created_at)
         VALUES (?, ?, ?, ?, ?, ?, ?, NOW(), ?, NOW())",
    )
    .bind(eval_id)
    .bind(sub_item_id)
    .bind(student_id)
    .bind(&status_upper)
    .bind(final_score)
    .bind(final_feedback.as_deref())
    .bind(teacher)
    .bind(payload.change_reason.as_deref())
    .execute(&mut *conn)
    .await?;
    }

    if is_pub != 0 {
        sqlx::query("UPDATE roadmap_sub_item_students SET is_exempted = ?, updated_at = NOW() WHERE sub_item_id = ? AND student_id = ?")
            .bind(status_upper == "EXEMPTED")
            .bind(sub_item_id)
            .bind(student_id)
            .execute(&mut *conn)
            .await?;
    }

    Ok(status_upper)
}

#[derive(Debug, Deserialize)]
pub struct PageQuery {
    pub page: Option<u64>,
    pub per_page: Option<u64>,
}

#[derive(Debug, Serialize, FromRow, ToSchema)]
pub struct GradebookStudentRow {
    pub student_public_id: String,
    pub student_name: String,
    pub completed_quizzes: i64,
    pub avg_quiz_score: Option<Decimal>,
    pub graded_assignments: i64,
    pub avg_assignment_score: Option<Decimal>,
}

/// Paginated Teacher Gradebook (default 25 students/page, preserving 2026-11-06 optimization).
#[utoipa::path(get, path = "/api/v1/classes/{class_public_id}/gradebook", responses((status = 200, body = PaginatedResponse<GradebookStudentRow>)))]
pub async fn class_gradebook(
    State(state): State<AppState>,
    auth: AuthContext,
    Path(class_public_id): Path<String>,
    Query(q): Query<PageQuery>,
) -> AppResult<Json<PaginatedResponse<GradebookStudentRow>>> {
    auth.require_role("teacher")?;
    if !is_valid_public_id(&class_public_id) {
        return Err(AppError::NotFound("Không tìm thấy lớp học.".to_string()));
    }

    let class_id = require_class_staff(&state, &auth, &class_public_id).await?;
    let page = q.page.unwrap_or(1).max(1);
    let per_page = q.per_page.unwrap_or(25).clamp(1, 100);
    let offset = (page - 1) * per_page;

    let total: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM class_members
         WHERE class_id = ? AND role = 'STUDENT' AND status = 'ACTIVE'",
    )
    .bind(class_id)
    .fetch_one(&state.db)
    .await?;

    let rows = sqlx::query_as::<_, GradebookStudentRow>(
        "SELECT u.public_id AS student_public_id, u.name AS student_name,
                (SELECT COUNT(*) FROM quiz_attempts qa
                 JOIN quiz_assignments qas ON qas.id = qa.quiz_assignment_id
                 WHERE qas.class_id = cm.class_id AND qa.student_id = u.id
                   AND qa.status IN ('SUBMITTED', 'TIMED_OUT', 'GRADED')) AS completed_quizzes,
                (SELECT ROUND(AVG(qa.final_score), 2) FROM quiz_attempts qa
                 JOIN quiz_assignments qas ON qas.id = qa.quiz_assignment_id
                 WHERE qas.class_id = cm.class_id AND qa.student_id = u.id
                   AND qa.status IN ('SUBMITTED', 'TIMED_OUT', 'GRADED')) AS avg_quiz_score,
                (SELECT COUNT(*) FROM submissions s
                 JOIN assignment_publications ap ON ap.id = s.assignment_publication_id
                 WHERE ap.class_id = cm.class_id AND s.student_id = u.id
                   AND s.deleted_at IS NULL AND s.score IS NOT NULL) AS graded_assignments,
                (SELECT ROUND(AVG(s.score), 2) FROM submissions s
                 JOIN assignment_publications ap ON ap.id = s.assignment_publication_id
                 WHERE ap.class_id = cm.class_id AND s.student_id = u.id
                   AND s.deleted_at IS NULL AND s.score IS NOT NULL) AS avg_assignment_score
         FROM class_members cm
         JOIN users u ON u.id = cm.user_id
         WHERE cm.class_id = ? AND cm.role = 'STUDENT' AND cm.status = 'ACTIVE'
         ORDER BY u.name ASC
         LIMIT ? OFFSET ?",
    )
    .bind(class_id)
    .bind(per_page as i64)
    .bind(offset as i64)
    .fetch_all(&state.db)
    .await?;

    Ok(Json(PaginatedResponse::new(
        rows,
        page,
        per_page,
        total.max(0) as u64,
    )))
}

async fn require_class_staff(
    state: &AppState,
    auth: &AuthContext,
    class_public_id: &str,
) -> AppResult<u64> {
    let class_id: Option<u64> = sqlx::query_scalar(
        "SELECT c.id FROM classes c
         LEFT JOIN class_members cm ON cm.class_id = c.id AND cm.user_id = ? AND cm.status = 'ACTIVE' AND cm.role IN ('OWNER','TEACHER','ASSISTANT')
         WHERE c.public_id = ? AND (c.workspace_id = ? OR c.workspace_id IS NULL)
           AND (c.owner_teacher_id = ? OR cm.id IS NOT NULL)
         LIMIT 1",
    )
    .bind(auth.user_id)
    .bind(class_public_id)
    .bind(auth.active_workspace_id)
    .bind(auth.user_id)
    .fetch_optional(&state.db)
    .await?;

    class_id
        .ok_or_else(|| AppError::Forbidden("Bạn không có quyền quản lý lớp học này.".to_string()))
}

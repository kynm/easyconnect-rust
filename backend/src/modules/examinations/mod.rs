use crate::app::AppState;
use crate::error::{AppError, AppResult};
use crate::modules::auth::AuthContext;
use crate::shared::{ApiResponse, is_valid_public_id, new_public_id};
use axum::extract::{Path, State};
use axum::routing::{get, post};
use axum::{Json, Router};
use chrono::{Duration, Utc};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sqlx::FromRow;
use std::collections::HashSet;
use std::sync::atomic::Ordering;
use utoipa::ToSchema;

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/api/v1/quizzes", get(list_quizzes))
        .route(
            "/api/v1/attempts/start/{assignment_public_id}",
            post(start_attempt),
        )
        .route(
            "/api/v1/attempts/{attempt_public_id}/answers",
            post(save_answer),
        )
        .route(
            "/api/v1/attempts/{attempt_public_id}/submit",
            post(submit_attempt),
        )
}

#[derive(Debug, Serialize, FromRow, ToSchema)]
pub struct QuizSummaryDto {
    pub public_id: String,
    pub title: String,
    pub default_duration: u32,
    pub total_score: Decimal,
    pub status: String,
    pub creation_mode: String,
}

#[utoipa::path(get, path = "/api/v1/quizzes", responses((status = 200, body = ApiResponse<Vec<QuizSummaryDto>>)))]
pub async fn list_quizzes(
    State(state): State<AppState>,
    auth: AuthContext,
) -> AppResult<Json<ApiResponse<Vec<QuizSummaryDto>>>> {
    auth.require_role("teacher")?;
    let quizzes = sqlx::query_as::<_, QuizSummaryDto>(
        "SELECT public_id, title, default_duration, total_score, status, creation_mode
         FROM quizzes
         WHERE owner_teacher_id = ?
           AND (? IS NULL OR workspace_id = ? OR workspace_id IS NULL)
         ORDER BY created_at DESC",
    )
    .bind(auth.user_id)
    .bind(auth.active_workspace_id)
    .bind(auth.active_workspace_id)
    .fetch_all(&state.db)
    .await?;

    Ok(Json(ApiResponse::ok(quizzes)))
}

#[derive(Debug, Serialize, ToSchema)]
pub struct SanitizedOptionDto {
    pub id: u64,
    pub content: String,
    pub sort_order: u32,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct AttemptQuestionDto {
    pub display_order: u32,
    pub question_type: String,
    pub content: String,
    pub score: Decimal,
    pub options: Vec<Value>,
    pub student_answer: Option<Value>,
    pub flagged_for_review: bool,
    pub media: Option<Value>,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct AttemptPayloadDto {
    pub attempt_public_id: String,
    pub attempt_number: u16,
    pub status: String,
    pub started_at: String,
    pub expires_at: String,
    pub server_now: String,
    pub remaining_seconds: i64,
    pub questions: Vec<AttemptQuestionDto>,
}

/// Strip `is_correct` from options snapshot while attempt is IN_PROGRESS (EC-QUIZ-003).
pub fn sanitize_options_for_student(raw: Option<Value>) -> Vec<Value> {
    let Some(Value::Array(items)) = raw else {
        return Vec::new();
    };
    items
        .into_iter()
        .map(|item| match item {
            Value::Object(mut map) => {
                map.remove("is_correct");
                Value::Object(map)
            }
            other => other,
        })
        .collect()
}

/// Pure domain auto-grading function matching PHP `AutoGradeService` semantics (Golden Master verified).
pub fn grade_question(
    question_type: &str,
    max_score: Decimal,
    options_snapshot: Option<&Value>,
    student_answer: Option<&Value>,
) -> (bool, Decimal) {
    let Some(ans) = student_answer else {
        return (false, Decimal::ZERO);
    };
    let Some(Value::Array(opts)) = options_snapshot else {
        return (false, Decimal::ZERO);
    };

    let correct_ids: HashSet<i64> = opts
        .iter()
        .filter_map(|o| {
            let is_correct = o
                .get("is_correct")
                .and_then(|v| v.as_bool().or_else(|| v.as_i64().map(|n| n != 0)))
                .unwrap_or(false);
            if is_correct {
                o.get("id").and_then(Value::as_i64)
            } else {
                None
            }
        })
        .collect();

    if correct_ids.is_empty() {
        return (false, Decimal::ZERO);
    }

    match question_type.to_ascii_uppercase().as_str() {
        "SINGLE_CHOICE" | "TRUE_FALSE" | "MCQ" => {
            let chosen = ans
                .as_i64()
                .or_else(|| ans.get("option_id").and_then(Value::as_i64))
                .or_else(|| {
                    ans.as_array()
                        .and_then(|a| if a.len() == 1 { a[0].as_i64() } else { None })
                });
            match chosen {
                Some(id) if correct_ids.len() == 1 && correct_ids.contains(&id) => {
                    (true, max_score)
                }
                _ => (false, Decimal::ZERO),
            }
        }
        "MULTIPLE_CHOICE" | "MULTI_SELECT" => {
            let chosen: HashSet<i64> = ans
                .as_array()
                .or_else(|| ans.get("option_ids").and_then(Value::as_array))
                .map(|arr| arr.iter().filter_map(Value::as_i64).collect())
                .unwrap_or_default();
            if !chosen.is_empty() && chosen == correct_ids {
                (true, max_score)
            } else {
                (false, Decimal::ZERO)
            }
        }
        _ => (false, Decimal::ZERO),
    }
}

#[utoipa::path(
    post,
    path = "/api/v1/attempts/start/{assignment_public_id}",
    responses((status = 200, body = ApiResponse<AttemptPayloadDto>))
)]
pub async fn start_attempt(
    State(state): State<AppState>,
    auth: AuthContext,
    Path(assignment_public_id): Path<String>,
) -> AppResult<Json<ApiResponse<AttemptPayloadDto>>> {
    auth.require_role("student")?;
    if !is_valid_public_id(&assignment_public_id) {
        return Err(AppError::NotFound(
            "Không tìm thấy bài kiểm tra.".to_string(),
        ));
    }

    #[derive(FromRow)]
    struct AssignmentRow {
        id: u64,
        quiz_id: u64,
        class_id: u64,
        duration_minutes: u32,
        attempt_limit: u16,
        status: String,
    }

    let assign = sqlx::query_as::<_, AssignmentRow>(
        "SELECT id, quiz_id, class_id, duration_minutes, attempt_limit, status
         FROM quiz_assignments WHERE public_id = ? LIMIT 1",
    )
    .bind(&assignment_public_id)
    .fetch_optional(&state.db)
    .await?
    .ok_or_else(|| AppError::NotFound("Không tìm thấy bài kiểm tra.".to_string()))?;

    if !assign.status.eq_ignore_ascii_case("PUBLISHED") {
        return Err(AppError::Forbidden(
            "Bài kiểm tra chưa được công bố.".to_string(),
        ));
    }

    // Verify ACTIVE STUDENT membership in target class
    let enrolled: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM class_members
         WHERE class_id = ? AND user_id = ? AND role = 'STUDENT' AND status = 'ACTIVE'",
    )
    .bind(assign.class_id)
    .bind(auth.user_id)
    .fetch_one(&state.db)
    .await?;
    if enrolled == 0 {
        return Err(AppError::Forbidden(
            "Bạn không phải học sinh đang hoạt động của lớp này.".to_string(),
        ));
    }

    let mut tx = state.db.begin().await?;

    // Check student override (EC-QUIZ-004)
    #[derive(FromRow)]
    struct OverrideRow {
        duration_minutes: Option<u32>,
        attempt_limit: Option<u16>,
    }
    let ov = sqlx::query_as::<_, OverrideRow>(
        "SELECT duration_minutes, attempt_limit FROM quiz_student_overrides
         WHERE quiz_assignment_id = ? AND student_id = ? LIMIT 1",
    )
    .bind(assign.id)
    .bind(auth.user_id)
    .fetch_optional(&mut *tx)
    .await?;

    let effective_duration = ov
        .as_ref()
        .and_then(|o| o.duration_minutes)
        .unwrap_or(assign.duration_minutes);
    let effective_limit = ov
        .as_ref()
        .and_then(|o| o.attempt_limit)
        .unwrap_or(assign.attempt_limit);

    // Check existing attempts for this student + assignment
    let attempt_count: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM quiz_attempts
         WHERE quiz_assignment_id = ? AND student_id = ? FOR UPDATE",
    )
    .bind(assign.id)
    .bind(auth.user_id)
    .fetch_one(&mut *tx)
    .await?;

    if effective_limit > 0 && attempt_count >= i64::from(effective_limit) {
        return Err(AppError::Forbidden(
            "Bạn đã sử dụng hết số lượt làm bài cho phép.".to_string(),
        ));
    }

    let now = Utc::now().naive_utc();
    let expires_at = now + Duration::minutes(i64::from(effective_duration));
    let attempt_pub = new_public_id();
    let attempt_number = (attempt_count + 1) as u16;

    let att_res = sqlx::query(
        "INSERT INTO quiz_attempts (public_id, quiz_assignment_id, student_id, attempt_number, status, started_at, expires_at, auto_score, manual_score, final_score, created_at, updated_at)
         VALUES (?, ?, ?, ?, 'IN_PROGRESS', ?, ?, 0.00, 0.00, 0.00, NOW(), NOW())",
    )
    .bind(&attempt_pub)
    .bind(assign.id)
    .bind(auth.user_id)
    .bind(attempt_number)
    .bind(now)
    .bind(expires_at)
    .execute(&mut *tx)
    .await?;
    let attempt_id = att_res.last_insert_id();

    // Freeze immutable snapshot of quiz questions + options (EC-QUIZ-001)
    #[derive(FromRow)]
    struct QuizQRow {
        question_id: u64,
        score: Decimal,
        q_type: String,
        content: String,
        media: Option<sqlx::types::Json<Value>>,
    }

    let quiz_questions = sqlx::query_as::<_, QuizQRow>(
        "SELECT qq.question_id, qq.score, q.type AS q_type, q.content, q.media
         FROM quiz_questions qq
         JOIN questions q ON q.id = qq.question_id
         WHERE qq.quiz_id = ?
         ORDER BY qq.sort_order ASC, qq.id ASC",
    )
    .bind(assign.quiz_id)
    .fetch_all(&mut *tx)
    .await?;

    #[derive(FromRow)]
    struct OptRow {
        id: u64,
        content: String,
        is_correct: i8,
        sort_order: u32,
    }

    let mut response_questions = Vec::with_capacity(quiz_questions.len());
    for (idx, q) in quiz_questions.into_iter().enumerate() {
        let opts = sqlx::query_as::<_, OptRow>(
            "SELECT id, content, is_correct, sort_order FROM question_options
             WHERE question_id = ? ORDER BY sort_order ASC, id ASC",
        )
        .bind(q.question_id)
        .fetch_all(&mut *tx)
        .await?;

        let opts_json = Value::Array(
            opts.into_iter()
                .map(|o| {
                    json!({
                        "id": o.id,
                        "content": o.content,
                        "is_correct": o.is_correct != 0,
                        "sort_order": o.sort_order
                    })
                })
                .collect(),
        );

        let display_order = (idx + 1) as u32;
        sqlx::query(
            "INSERT INTO attempt_questions (quiz_attempt_id, original_question_id, question_type, content, score, display_order, options_snapshot, flagged_for_review, media, created_at, updated_at)
             VALUES (?, ?, ?, ?, ?, ?, ?, 0, ?, NOW(), NOW())",
        )
        .bind(attempt_id)
        .bind(q.question_id)
        .bind(&q.q_type)
        .bind(&q.content)
        .bind(q.score)
        .bind(display_order)
        .bind(sqlx::types::Json(&opts_json))
        .bind(q.media.as_ref().map(|m| sqlx::types::Json(&m.0)))
        .execute(&mut *tx)
        .await?;

        response_questions.push(AttemptQuestionDto {
            display_order,
            question_type: q.q_type,
            content: q.content,
            score: q.score,
            options: sanitize_options_for_student(Some(opts_json)),
            student_answer: None,
            flagged_for_review: false,
            media: q.media.map(|m| m.0),
        });
    }

    tx.commit().await?;

    Ok(Json(ApiResponse::ok(AttemptPayloadDto {
        attempt_public_id: attempt_pub,
        attempt_number,
        status: "IN_PROGRESS".to_string(),
        started_at: now.to_string(),
        expires_at: expires_at.to_string(),
        server_now: now.to_string(),
        remaining_seconds: (expires_at - now).num_seconds().max(0),
        questions: response_questions,
    })))
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct SaveAnswerRequest {
    pub display_order: u32,
    pub student_answer: Value,
    pub flagged_for_review: Option<bool>,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct SaveAnswerResponse {
    pub saved: bool,
    pub status: String,
    pub remaining_seconds: i64,
}

#[utoipa::path(
    post,
    path = "/api/v1/attempts/{attempt_public_id}/answers",
    request_body = SaveAnswerRequest,
    responses((status = 200, body = ApiResponse<SaveAnswerResponse>))
)]
pub async fn save_answer(
    State(state): State<AppState>,
    auth: AuthContext,
    Path(attempt_public_id): Path<String>,
    Json(payload): Json<SaveAnswerRequest>,
) -> AppResult<Json<ApiResponse<SaveAnswerResponse>>> {
    auth.require_role("student")?;
    if !is_valid_public_id(&attempt_public_id) {
        return Err(AppError::NotFound(
            "Không tìm thấy lượt làm bài.".to_string(),
        ));
    }

    state
        .metrics
        .exam_autosave_total
        .fetch_add(1, Ordering::Relaxed);

    let mut tx = state.db.begin().await?;

    #[derive(FromRow)]
    struct AttemptLockRow {
        id: u64,
        student_id: u64,
        status: String,
        expires_at: chrono::NaiveDateTime,
    }

    // Row lock prevents race between autosave and submit (EC-QUIZ-002)
    let attempt = sqlx::query_as::<_, AttemptLockRow>(
        "SELECT id, student_id, status, expires_at FROM quiz_attempts WHERE public_id = ? FOR UPDATE",
    )
    .bind(&attempt_public_id)
    .fetch_optional(&mut *tx)
    .await?
    .ok_or_else(|| AppError::NotFound("Không tìm thấy lượt làm bài.".to_string()))?;

    if attempt.student_id != auth.user_id {
        return Err(AppError::Forbidden(
            "Bạn không có quyền cập nhật lượt làm bài này.".to_string(),
        ));
    }

    if !attempt.status.eq_ignore_ascii_case("IN_PROGRESS") {
        return Err(AppError::Conflict(
            "Bài kiểm tra đã được nộp và không thể chỉnh sửa.".to_string(),
        ));
    }

    let now = Utc::now().naive_utc();
    if now > attempt.expires_at {
        finalize_attempt_in_tx(&mut tx, attempt.id, true).await?;
        tx.commit().await?;
        return Err(AppError::Conflict(
            "Đã hết thời gian làm bài. Hệ thống đã tự động nộp bài của bạn.".to_string(),
        ));
    }

    let affected = sqlx::query(
        "UPDATE attempt_questions
         SET student_answer = ?, flagged_for_review = COALESCE(?, flagged_for_review), updated_at = NOW()
         WHERE quiz_attempt_id = ? AND display_order = ?",
    )
    .bind(sqlx::types::Json(&payload.student_answer))
    .bind(payload.flagged_for_review.map(i8::from))
    .bind(attempt.id)
    .bind(payload.display_order)
    .execute(&mut *tx)
    .await?
    .rows_affected();

    if affected == 0 {
        return Err(AppError::NotFound(
            "Câu hỏi không tồn tại trong lượt làm bài này.".to_string(),
        ));
    }

    tx.commit().await?;

    Ok(Json(ApiResponse::ok(SaveAnswerResponse {
        saved: true,
        status: "IN_PROGRESS".to_string(),
        remaining_seconds: (attempt.expires_at - now).num_seconds().max(0),
    })))
}

#[derive(Debug, Serialize, ToSchema)]
pub struct SubmitAttemptResponse {
    pub attempt_public_id: String,
    pub status: String,
    pub final_score: Decimal,
}

#[utoipa::path(
    post,
    path = "/api/v1/attempts/{attempt_public_id}/submit",
    responses((status = 200, body = ApiResponse<SubmitAttemptResponse>))
)]
pub async fn submit_attempt(
    State(state): State<AppState>,
    auth: AuthContext,
    Path(attempt_public_id): Path<String>,
) -> AppResult<Json<ApiResponse<SubmitAttemptResponse>>> {
    auth.require_role("student")?;
    if !is_valid_public_id(&attempt_public_id) {
        return Err(AppError::NotFound(
            "Không tìm thấy lượt làm bài.".to_string(),
        ));
    }

    state
        .metrics
        .exam_submit_total
        .fetch_add(1, Ordering::Relaxed);

    let mut tx = state.db.begin().await?;

    #[derive(FromRow)]
    struct AttemptSubmitRow {
        id: u64,
        student_id: u64,
        status: String,
        expires_at: chrono::NaiveDateTime,
        final_score: Decimal,
    }

    let attempt = sqlx::query_as::<_, AttemptSubmitRow>(
        "SELECT id, student_id, status, expires_at, final_score
         FROM quiz_attempts WHERE public_id = ? FOR UPDATE",
    )
    .bind(&attempt_public_id)
    .fetch_optional(&mut *tx)
    .await?
    .ok_or_else(|| AppError::NotFound("Không tìm thấy lượt làm bài.".to_string()))?;

    if attempt.student_id != auth.user_id {
        return Err(AppError::Forbidden(
            "Bạn không có quyền nộp lượt làm bài này.".to_string(),
        ));
    }

    // Idempotent submit: repeated submit returns already-finalized result without re-grading
    if !attempt.status.eq_ignore_ascii_case("IN_PROGRESS") {
        tx.commit().await?;
        return Ok(Json(ApiResponse::ok(SubmitAttemptResponse {
            attempt_public_id,
            status: attempt.status,
            final_score: attempt.final_score,
        })));
    }

    let is_timed_out = Utc::now().naive_utc() > attempt.expires_at;
    let (status, final_score) = finalize_attempt_in_tx(&mut tx, attempt.id, is_timed_out).await?;
    tx.commit().await?;

    Ok(Json(ApiResponse::ok(SubmitAttemptResponse {
        attempt_public_id,
        status,
        final_score,
    })))
}

pub async fn finalize_attempt_in_tx(
    tx: &mut sqlx::Transaction<'_, sqlx::MySql>,
    attempt_id: u64,
    is_timed_out: bool,
) -> AppResult<(String, Decimal)> {
    #[derive(FromRow)]
    struct SnapRow {
        id: u64,
        question_type: String,
        score: Decimal,
        options_snapshot: Option<sqlx::types::Json<Value>>,
        student_answer: Option<sqlx::types::Json<Value>>,
    }

    let rows = sqlx::query_as::<_, SnapRow>(
        "SELECT id, question_type, score, options_snapshot, student_answer
         FROM attempt_questions WHERE quiz_attempt_id = ?",
    )
    .bind(attempt_id)
    .fetch_all(&mut **tx)
    .await?;

    let mut total_auto = Decimal::ZERO;
    for r in rows {
        let (is_correct, earned) = grade_question(
            &r.question_type,
            r.score,
            r.options_snapshot.as_ref().map(|j| &j.0),
            r.student_answer.as_ref().map(|j| &j.0),
        );
        total_auto += earned;

        sqlx::query(
            "UPDATE attempt_questions SET is_correct = ?, earned_score = ?, updated_at = NOW() WHERE id = ?",
        )
        .bind(i8::from(is_correct))
        .bind(earned)
        .bind(r.id)
        .execute(&mut **tx)
        .await?;
    }

    let new_status = if is_timed_out {
        "TIMED_OUT"
    } else {
        "SUBMITTED"
    };
    sqlx::query(
        "UPDATE quiz_attempts
         SET status = ?, submitted_at = NOW(), auto_score = ?, final_score = ?, updated_at = NOW()
         WHERE id = ?",
    )
    .bind(new_status)
    .bind(total_auto)
    .bind(total_auto)
    .bind(attempt_id)
    .execute(&mut **tx)
    .await?;

    Ok((new_status.to_string(), total_auto))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_opts() -> Value {
        json!([
            { "id": 10, "content": "A", "is_correct": false, "sort_order": 1 },
            { "id": 11, "content": "B", "is_correct": true, "sort_order": 2 },
            { "id": 12, "content": "C", "is_correct": false, "sort_order": 3 }
        ])
    }

    #[test]
    fn sanitize_strips_is_correct() {
        let cleaned = sanitize_options_for_student(Some(sample_opts()));
        assert_eq!(cleaned.len(), 3);
        for opt in cleaned {
            assert!(opt.get("is_correct").is_none());
        }
    }

    #[test]
    fn golden_master_single_choice_grading() {
        let opts = sample_opts();
        let score = Decimal::new(250, 2); // 2.50
        assert_eq!(
            grade_question("SINGLE_CHOICE", score, Some(&opts), Some(&json!(11))),
            (true, score)
        );
        assert_eq!(
            grade_question("SINGLE_CHOICE", score, Some(&opts), Some(&json!(10))),
            (false, Decimal::ZERO)
        );
        assert_eq!(
            grade_question("SINGLE_CHOICE", score, Some(&opts), None),
            (false, Decimal::ZERO)
        );
    }

    #[test]
    fn golden_master_multiple_choice_exact_match() {
        let opts = json!([
            { "id": 1, "content": "A", "is_correct": true },
            { "id": 2, "content": "B", "is_correct": true },
            { "id": 3, "content": "C", "is_correct": false }
        ]);
        let score = Decimal::new(200, 2);
        assert_eq!(
            grade_question("MULTIPLE_CHOICE", score, Some(&opts), Some(&json!([1, 2]))),
            (true, score)
        );
        assert_eq!(
            grade_question("MULTIPLE_CHOICE", score, Some(&opts), Some(&json!([1]))),
            (false, Decimal::ZERO)
        );
        assert_eq!(
            grade_question(
                "MULTIPLE_CHOICE",
                score,
                Some(&opts),
                Some(&json!([1, 2, 3]))
            ),
            (false, Decimal::ZERO)
        );
    }
}

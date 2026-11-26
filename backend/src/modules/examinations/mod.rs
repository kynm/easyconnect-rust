use crate::app::AppState;
use crate::error::{AppError, AppResult};
use crate::modules::auth::AuthContext;
use crate::security::audit::record_audit;
use crate::shared::{ApiResponse, is_valid_public_id, new_public_id};
use axum::extract::{Path, State};
use axum::routing::{delete, get, post};
use axum::{Json, Router};
use chrono::{Duration, Timelike, Utc};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use sqlx::FromRow;
use std::collections::HashSet;
use std::sync::atomic::Ordering;
use utoipa::ToSchema;

pub mod extra;

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/api/v1/quizzes", get(list_quizzes).post(create_quiz))
        .route("/api/v1/quizzes/{public_id}", delete(delete_quiz))
        .route(
            "/api/v1/quiz-assignments",
            get(extra::list_quiz_assignments).post(assign_quiz),
        )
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
        .route(
            "/api/v1/attempts/{attempt_public_id}/adjust-score",
            post(adjust_attempt_score),
        )
        .merge(extra::extra_router())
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
    pub public_id: String,
    pub content: String,
    pub sort_order: u64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub is_correct: Option<bool>,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct AttemptQuestionDto {
    pub display_order: u32,
    pub question_type: String,
    pub content: String,
    pub score: Decimal,
    pub options: Vec<SanitizedOptionDto>,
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

struct SnapshotOption<'a> {
    id: u64,
    public_id: String,
    value: &'a Value,
}

fn snapshot_options<'a>(
    snapshot: Option<&'a Value>,
    attempt_public_id: &str,
    display_order: u32,
) -> Vec<SnapshotOption<'a>> {
    let Some(items) = snapshot.and_then(Value::as_array) else {
        return Vec::new();
    };
    let mut prefix = Sha256::new();
    prefix.update(b"easyconnect:attempt-option:v1");
    prefix.update(attempt_public_id.to_ascii_uppercase());
    prefix.update(display_order.to_be_bytes());
    items
        .iter()
        .enumerate()
        .filter_map(|(index, value)| {
            let id = value.get("id")?.as_u64()?;
            // The immutable order supplies a stable public identifier even for historical snapshots.
            let mut hash = prefix.clone();
            hash.update((index as u64).to_be_bytes());
            let mut bytes = [0; 16];
            bytes.copy_from_slice(&hash.finalize()[..16]);
            let public_id = ulid::Ulid::from(u128::from_be_bytes(bytes)).to_string();
            Some(SnapshotOption {
                id,
                public_id,
                value,
            })
        })
        .collect()
}

fn present_options(options: &[SnapshotOption<'_>], show_answers: bool) -> Vec<SanitizedOptionDto> {
    options
        .iter()
        .map(|option| SanitizedOptionDto {
            public_id: option.public_id.clone(),
            content: option.value["content"]
                .as_str()
                .unwrap_or_default()
                .to_owned(),
            sort_order: option.value["sort_order"].as_u64().unwrap_or_default(),
            is_correct: show_answers.then(|| {
                let flag = &option.value["is_correct"];
                flag.as_bool()
                    .or_else(|| flag.as_i64().map(|n| n != 0))
                    .unwrap_or(false)
            }),
        })
        .collect()
}

fn is_choice_question(question_type: &str) -> bool {
    matches!(
        question_type.to_ascii_uppercase().as_str(),
        "SINGLE_CHOICE" | "TRUE_FALSE" | "MCQ" | "MULTIPLE_CHOICE" | "MULTI_SELECT"
    )
}

fn map_selection<E>(
    selection: &Value,
    mut map: impl FnMut(&Value) -> Result<Value, E>,
) -> Result<Value, E> {
    match selection {
        Value::Array(values) => values
            .iter()
            .map(&mut map)
            .collect::<Result<Vec<_>, _>>()
            .map(Value::Array),
        Value::Null => Ok(Value::Null),
        value => map(value),
    }
}

fn present_answer(answer: Value, question_type: &str, options: &[SnapshotOption<'_>]) -> Value {
    if !is_choice_question(question_type) {
        return answer;
    }
    let selection = answer
        .get(choice_answer_key(question_type))
        .unwrap_or(&answer);
    map_selection(selection, |value| {
        let id = value.as_u64().or_else(|| value.as_str()?.parse().ok());
        Ok::<_, std::convert::Infallible>(
            options
                .iter()
                .find(|option| Some(option.id) == id)
                .map(|option| json!(option.public_id))
                .unwrap_or(Value::Null),
        )
    })
    .unwrap_or(Value::Null)
}

fn choice_answer_key(question_type: &str) -> &'static str {
    if question_type.eq_ignore_ascii_case("MULTIPLE_CHOICE")
        || question_type.eq_ignore_ascii_case("MULTI_SELECT")
    {
        "option_ids"
    } else {
        "option_id"
    }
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

    if !assign.status.eq_ignore_ascii_case("PUBLISHED")
        && !assign.status.eq_ignore_ascii_case("ACTIVE")
    {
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

    // Resume existing non-expired IN_PROGRESS attempt (prevents lockout on page refresh)
    #[derive(FromRow)]
    struct ActiveAttemptRow {
        id: u64,
        public_id: String,
        attempt_number: u16,
        started_at: chrono::DateTime<Utc>,
        expires_at: chrono::DateTime<Utc>,
    }
    let existing_active = sqlx::query_as::<_, ActiveAttemptRow>(
        "SELECT id, public_id, attempt_number, started_at, expires_at
         FROM quiz_attempts
         WHERE quiz_assignment_id = ? AND student_id = ? AND status = 'IN_PROGRESS' AND expires_at > NOW()
         ORDER BY id DESC LIMIT 1 FOR UPDATE",
    )
    .bind(assign.id)
    .bind(auth.user_id)
    .fetch_optional(&mut *tx)
    .await?;

    if let Some(active) = existing_active {
        #[derive(FromRow)]
        struct ExistingQRow {
            display_order: u32,
            question_type: String,
            content: String,
            score: Decimal,
            options_snapshot: Option<sqlx::types::Json<Value>>,
            student_answer: Option<sqlx::types::Json<Value>>,
            flagged_for_review: i8,
            media: Option<sqlx::types::Json<Value>>,
        }
        let existing_qs = sqlx::query_as::<_, ExistingQRow>(
            "SELECT display_order, question_type, content, score, options_snapshot, student_answer, flagged_for_review, media
             FROM attempt_questions
             WHERE quiz_attempt_id = ?
             ORDER BY display_order ASC, id ASC",
        )
        .bind(active.id)
        .fetch_all(&mut *tx)
        .await?;
        tx.commit().await?;

        let now = Utc::now();
        let questions = existing_qs
            .into_iter()
            .map(|q| {
                let options = snapshot_options(
                    q.options_snapshot.as_ref().map(|j| &j.0),
                    &active.public_id,
                    q.display_order,
                );
                let student_answer = q
                    .student_answer
                    .map(|j| present_answer(j.0, &q.question_type, &options));
                AttemptQuestionDto {
                    display_order: q.display_order,
                    question_type: q.question_type,
                    content: q.content,
                    score: q.score,
                    options: present_options(&options, false),
                    student_answer,
                    flagged_for_review: q.flagged_for_review != 0,
                    media: q.media.map(|j| j.0),
                }
            })
            .collect();

        return Ok(Json(ApiResponse::ok(AttemptPayloadDto {
            attempt_public_id: active.public_id,
            attempt_number: active.attempt_number,
            status: "IN_PROGRESS".to_string(),
            started_at: active.started_at.naive_utc().to_string(),
            expires_at: active.expires_at.naive_utc().to_string(),
            server_now: now.naive_utc().to_string(),
            remaining_seconds: (active.expires_at - now).num_seconds().max(0),
            questions,
        })));
    }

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
    // Return the same second-precision deadline that MySQL persists in TIMESTAMP.
    let now = now.with_nanosecond(0).unwrap_or(now);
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
            options: present_options(
                &snapshot_options(Some(&opts_json), &attempt_pub, display_order),
                false,
            ),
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
        expires_at: chrono::DateTime<Utc>,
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

    let now = Utc::now();
    if now > attempt.expires_at {
        finalize_attempt_in_tx(&mut tx, attempt.id, true).await?;
        tx.commit().await?;
        return Err(AppError::Conflict(
            "Đã hết thời gian làm bài. Hệ thống đã tự động nộp bài của bạn.".to_string(),
        ));
    }

    let (question_type, snapshot): (String, Option<sqlx::types::Json<Value>>) = sqlx::query_as(
        "SELECT question_type, options_snapshot FROM attempt_questions
         WHERE quiz_attempt_id = ? AND display_order = ? FOR UPDATE",
    )
    .bind(attempt.id)
    .bind(payload.display_order)
    .fetch_optional(&mut *tx)
    .await?
    .ok_or_else(|| {
        AppError::NotFound("Câu hỏi không tồn tại trong lượt làm bài này.".to_string())
    })?;

    let answer = if is_choice_question(&question_type) {
        let options = snapshot_options(
            snapshot.as_ref().map(|j| &j.0),
            &attempt_public_id,
            payload.display_order,
        );
        let resolve_option = |value: &Value| {
            options
                .iter()
                .find(|option| {
                    Some(option.public_id.as_str()) == value.as_str()
                        || Some(option.id) == value.as_u64()
                })
                .map(|option| json!(option.id))
                .ok_or_else(|| {
                    AppError::Validation("Lựa chọn không thuộc câu hỏi này.".to_string())
                })
        };
        if let Value::Object(fields) = &payload.student_answer {
            let key = choice_answer_key(&question_type);
            let selection = fields
                .get(key)
                .ok_or_else(|| AppError::Validation("Lựa chọn không hợp lệ.".to_string()))?;
            json!({ (key): map_selection(selection, resolve_option)? })
        } else {
            map_selection(&payload.student_answer, resolve_option)?
        }
    } else {
        payload.student_answer
    };

    sqlx::query(
        "UPDATE attempt_questions
         SET student_answer = ?, flagged_for_review = COALESCE(?, flagged_for_review), updated_at = NOW()
         WHERE quiz_attempt_id = ? AND display_order = ?",
    )
    .bind(sqlx::types::Json(&answer))
    .bind(payload.flagged_for_review.map(i8::from))
    .bind(attempt.id)
    .bind(payload.display_order)
    .execute(&mut *tx)
    .await?;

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
    pub final_score: Option<Decimal>,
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
        expires_at: chrono::DateTime<Utc>,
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

    // Repeated submissions read the finalized result without re-grading it.
    let (status, score) = if attempt.status.eq_ignore_ascii_case("IN_PROGRESS") {
        let is_timed_out = Utc::now() > attempt.expires_at;
        finalize_attempt_in_tx(&mut tx, attempt.id, is_timed_out).await?
    } else {
        (attempt.status, attempt.final_score)
    };
    let access = extra::ResultAccess::for_attempt(&mut tx, attempt.id).await?;
    let final_score = access.can_show_score(&status).then_some(score);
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

#[derive(Debug, Deserialize, ToSchema)]
pub struct CreateQuizRequest {
    pub title: String,
    pub description: Option<String>,
    pub default_duration: Option<u32>,
    pub question_public_ids: Vec<String>,
}

pub async fn create_quiz(
    State(state): State<AppState>,
    auth: AuthContext,
    Json(payload): Json<CreateQuizRequest>,
) -> AppResult<Json<ApiResponse<QuizSummaryDto>>> {
    auth.require_role("teacher")?;
    let title = payload.title.trim();
    if title.len() < 2 || title.len() > 200 {
        return Err(AppError::Validation(
            "Tên đề kiểm tra phải từ 2 đến 200 ký tự.".to_string(),
        ));
    }
    if payload.question_public_ids.is_empty() {
        return Err(AppError::Validation(
            "Đề kiểm tra phải có ít nhất 1 câu hỏi.".to_string(),
        ));
    }

    let duration = payload.default_duration.unwrap_or(15).clamp(1, 300);
    let mut tx = state.db.begin().await?;

    #[derive(FromRow)]
    struct QLookup {
        id: u64,
        default_score: Decimal,
    }

    let mut resolved = Vec::with_capacity(payload.question_public_ids.len());
    let mut total_score = Decimal::ZERO;
    for q_pub in &payload.question_public_ids {
        if !is_valid_public_id(q_pub) {
            return Err(AppError::Validation(
                "Mã câu hỏi ULID không hợp lệ.".to_string(),
            ));
        }
        let q = sqlx::query_as::<_, QLookup>(
            "SELECT id, default_score FROM questions WHERE public_id = ? AND owner_teacher_id = ? LIMIT 1",
        )
        .bind(q_pub)
        .bind(auth.user_id)
        .fetch_optional(&mut *tx)
        .await?
        .ok_or_else(|| AppError::Forbidden("Câu hỏi không thuộc quyền sở hữu của bạn.".to_string()))?;
        total_score += q.default_score;
        resolved.push(q);
    }

    let public_id = new_public_id();
    let res = sqlx::query(
        "INSERT INTO quizzes (public_id, owner_teacher_id, workspace_id, title, description, default_duration, total_score, status, creation_mode, created_at, updated_at)
         VALUES (?, ?, ?, ?, ?, ?, ?, 'PUBLISHED', 'STANDARD', NOW(), NOW())",
    )
    .bind(&public_id)
    .bind(auth.user_id)
    .bind(auth.active_workspace_id)
    .bind(title)
    .bind(payload.description.as_deref())
    .bind(duration)
    .bind(total_score)
    .execute(&mut *tx)
    .await?;
    let quiz_id = res.last_insert_id();

    for (idx, q) in resolved.iter().enumerate() {
        sqlx::query(
            "INSERT INTO quiz_questions (quiz_id, question_id, score, sort_order, created_at, updated_at)
             VALUES (?, ?, ?, ?, NOW(), NOW())",
        )
        .bind(quiz_id)
        .bind(q.id)
        .bind(q.default_score)
        .bind((idx + 1) as u32)
        .execute(&mut *tx)
        .await?;
    }

    tx.commit().await?;

    Ok(Json(ApiResponse::ok(QuizSummaryDto {
        public_id,
        title: title.to_string(),
        default_duration: duration,
        total_score,
        status: "PUBLISHED".to_string(),
        creation_mode: "STANDARD".to_string(),
    })))
}

/// EC-QUIZ-006: Reject delete if assigned; archive if historical attempts exist; hard delete only when unassigned + zero attempts.
pub async fn delete_quiz(
    State(state): State<AppState>,
    auth: AuthContext,
    Path(public_id): Path<String>,
) -> AppResult<Json<ApiResponse<Value>>> {
    auth.require_role("teacher")?;
    if !is_valid_public_id(&public_id) {
        return Err(AppError::NotFound(
            "Không tìm thấy đề kiểm tra.".to_string(),
        ));
    }

    let mut tx = state.db.begin().await?;
    let quiz_id: u64 = sqlx::query_scalar(
        "SELECT id FROM quizzes WHERE public_id = ? AND owner_teacher_id = ? FOR UPDATE",
    )
    .bind(&public_id)
    .bind(auth.user_id)
    .fetch_optional(&mut *tx)
    .await?
    .ok_or_else(|| AppError::NotFound("Không tìm thấy đề kiểm tra.".to_string()))?;

    let assigned_count: i64 =
        sqlx::query_scalar("SELECT COUNT(*) FROM quiz_assignments WHERE quiz_id = ?")
            .bind(quiz_id)
            .fetch_one(&mut *tx)
            .await?;
    if assigned_count > 0 {
        return Err(AppError::Conflict(
            "Đề kiểm tra đang được giao cho lớp học. Hãy gỡ khỏi lớp trước khi xóa.".to_string(),
        ));
    }

    let attempt_count: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM quiz_attempts qa
         JOIN quiz_assignments qas ON qas.id = qa.quiz_assignment_id
         WHERE qas.quiz_id = ?",
    )
    .bind(quiz_id)
    .fetch_one(&mut *tx)
    .await?;

    let outcome = if attempt_count > 0 {
        sqlx::query("UPDATE quizzes SET status = 'ARCHIVED', updated_at = NOW() WHERE id = ?")
            .bind(quiz_id)
            .execute(&mut *tx)
            .await?;
        "ARCHIVED"
    } else {
        sqlx::query("DELETE FROM quiz_questions WHERE quiz_id = ?")
            .bind(quiz_id)
            .execute(&mut *tx)
            .await?;
        sqlx::query("DELETE FROM quizzes WHERE id = ?")
            .bind(quiz_id)
            .execute(&mut *tx)
            .await?;
        "DELETED"
    };
    tx.commit().await?;

    Ok(Json(ApiResponse::ok(json!({ "action": outcome }))))
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct AssignQuizRequest {
    pub quiz_public_id: String,
    pub class_public_id: String,
    pub duration_minutes: Option<u32>,
    pub attempt_limit: Option<u16>,
}

pub async fn assign_quiz(
    State(state): State<AppState>,
    auth: AuthContext,
    Json(payload): Json<AssignQuizRequest>,
) -> AppResult<Json<ApiResponse<Value>>> {
    auth.require_role("teacher")?;
    if !is_valid_public_id(&payload.quiz_public_id) || !is_valid_public_id(&payload.class_public_id)
    {
        return Err(AppError::Validation("ULID không hợp lệ.".to_string()));
    }

    #[derive(FromRow)]
    struct QuizRow {
        id: u64,
        default_duration: u32,
    }
    let quiz = sqlx::query_as::<_, QuizRow>(
        "SELECT id, default_duration FROM quizzes WHERE public_id = ? AND owner_teacher_id = ? LIMIT 1",
    )
    .bind(&payload.quiz_public_id)
    .bind(auth.user_id)
    .fetch_optional(&state.db)
    .await?
    .ok_or_else(|| AppError::Forbidden("Đề kiểm tra không thuộc quyền sở hữu của bạn.".to_string()))?;

    let class_id: u64 = sqlx::query_scalar(
        "SELECT c.id FROM classes c
         LEFT JOIN class_members cm ON cm.class_id = c.id AND cm.user_id = ? AND cm.status = 'ACTIVE' AND cm.role IN ('OWNER','TEACHER','ASSISTANT')
         WHERE c.public_id = ? AND (c.owner_teacher_id = ? OR cm.id IS NOT NULL)
         LIMIT 1",
    )
    .bind(auth.user_id)
    .bind(&payload.class_public_id)
    .bind(auth.user_id)
    .fetch_optional(&state.db)
    .await?
    .ok_or_else(|| AppError::Forbidden("Bạn không có quyền giao đề cho lớp học này.".to_string()))?;

    let assign_pub = new_public_id();
    let duration = payload.duration_minutes.unwrap_or(quiz.default_duration);
    let limit = payload.attempt_limit.unwrap_or(1);

    sqlx::query(
        "INSERT INTO quiz_assignments (public_id, quiz_id, class_id, duration_minutes, attempt_limit, shuffle_questions, shuffle_options, show_score_policy, show_answer_policy, status, creation_mode, retake_mode, created_at, updated_at)
         VALUES (?, ?, ?, ?, ?, 0, 0, 'AFTER_SUBMIT', 'AFTER_SUBMIT', 'PUBLISHED', 'STANDARD', 'HIGHEST', NOW(), NOW())",
    )
    .bind(&assign_pub)
    .bind(quiz.id)
    .bind(class_id)
    .bind(duration)
    .bind(limit)
    .execute(&state.db)
    .await?;

    Ok(Json(ApiResponse::ok(json!({
        "assignment_public_id": assign_pub,
        "duration_minutes": duration,
        "attempt_limit": limit
    }))))
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct AdjustScoreRequest {
    pub adjusted_score: Decimal,
    pub reason: String,
}

/// EC-QUIZ-005: Teacher score adjustment requires reason >= 3 chars, preserves student_answer, caps at total_score, writes audit_logs.
pub async fn adjust_attempt_score(
    State(state): State<AppState>,
    auth: AuthContext,
    Path(attempt_public_id): Path<String>,
    Json(payload): Json<AdjustScoreRequest>,
) -> AppResult<Json<ApiResponse<Value>>> {
    auth.require_role("teacher")?;
    if !is_valid_public_id(&attempt_public_id) {
        return Err(AppError::NotFound(
            "Không tìm thấy lượt làm bài.".to_string(),
        ));
    }
    let reason = payload.reason.trim();
    if reason.chars().count() < 3 {
        return Err(AppError::Validation(
            "Lý do điều chỉnh điểm phải có ít nhất 3 ký tự.".to_string(),
        ));
    }

    let mut tx = state.db.begin().await?;

    #[derive(FromRow)]
    struct AdjustRow {
        id: u64,
        class_id: u64,
        status: String,
        final_score: Decimal,
        total_score: Decimal,
    }

    let row = sqlx::query_as::<_, AdjustRow>(
        "SELECT qa.id, qas.class_id, qa.status, qa.final_score, q.total_score
         FROM quiz_attempts qa
         JOIN quiz_assignments qas ON qas.id = qa.quiz_assignment_id
         JOIN quizzes q ON q.id = qas.quiz_id
         WHERE qa.public_id = ? FOR UPDATE",
    )
    .bind(&attempt_public_id)
    .fetch_optional(&mut *tx)
    .await?
    .ok_or_else(|| AppError::NotFound("Không tìm thấy lượt làm bài.".to_string()))?;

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
            "Bạn không có quyền điều chỉnh điểm lượt thi này.".to_string(),
        ));
    }

    if !matches!(row.status.as_str(), "SUBMITTED" | "TIMED_OUT" | "GRADED") {
        return Err(AppError::Conflict(
            "Chỉ được điều chỉnh điểm cho bài thi đã nộp.".to_string(),
        ));
    }

    if payload.adjusted_score < Decimal::ZERO || payload.adjusted_score > row.total_score {
        return Err(AppError::Validation(format!(
            "Điểm điều chỉnh phải nằm trong khoảng 0 đến {}.",
            row.total_score
        )));
    }

    sqlx::query(
        "UPDATE quiz_attempts
         SET manual_score = ?, final_score = ?, status = 'GRADED', graded_by = ?, graded_at = NOW(), feedback = ?, updated_at = NOW()
         WHERE id = ?",
    )
    .bind(payload.adjusted_score)
    .bind(payload.adjusted_score)
    .bind(auth.user_id)
    .bind(reason)
    .bind(row.id)
    .execute(&mut *tx)
    .await?;
    tx.commit().await?;

    record_audit(
        &state.db,
        Some(auth.user_id),
        "QUIZ_SCORE_ADJUSTED",
        Some("QuizAttempt"),
        Some(row.id),
        json!({
            "attempt_public_id": attempt_public_id,
            "previous_score": row.final_score.to_string(),
            "new_score": payload.adjusted_score.to_string(),
            "reason": reason
        }),
        None,
        None,
    )
    .await;

    Ok(Json(ApiResponse::ok(json!({
        "attempt_public_id": attempt_public_id,
        "previous_score": row.final_score,
        "final_score": payload.adjusted_score,
        "status": "GRADED"
    }))))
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
    fn public_options_preserve_old_answers_and_hide_grading_fields() {
        let snapshot = sample_opts();
        let options = snapshot_options(Some(&snapshot), "01JQAAAAAAAAAAAAAAAAAAAAAA", 1);
        let cleaned = present_options(&options, false);
        assert_eq!(cleaned.len(), 3);
        assert!(cleaned.iter().all(|option| option.is_correct.is_none()));
        assert_ne!(options[0].public_id, options[1].public_id);
        let different_question = snapshot_options(Some(&snapshot), "01JQAAAAAAAAAAAAAAAAAAAAAA", 2);
        assert_ne!(options[0].public_id, different_question[0].public_id);
        assert_eq!(
            present_answer(json!({"option_id": 11}), "SINGLE_CHOICE", &options),
            json!(options[1].public_id)
        );
        assert_eq!(
            present_answer(json!(["10", "11"]), "MULTIPLE_CHOICE", &options),
            json!([options[0].public_id, options[1].public_id])
        );
        assert_eq!(
            present_answer(json!(789), "SINGLE_CHOICE", &options),
            Value::Null
        );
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

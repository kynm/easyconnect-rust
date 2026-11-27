use crate::app::AppState;
use crate::error::{AppError, AppResult};
use crate::modules::auth::AuthContext;
use crate::shared::{ApiResponse, is_valid_public_id};
use axum::extract::{Path, Query, State};
use axum::routing::get;
use axum::{Json, Router};
use chrono::{DateTime, Utc};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sqlx::{FromRow, MySql, MySqlPool, Transaction};
use std::collections::HashMap;

pub fn extra_router() -> Router<AppState> {
    Router::new()
        .route("/api/v1/attempts", get(list_my_attempts))
        .route(
            "/api/v1/attempts/{attempt_public_id}/review",
            get(review_attempt),
        )
        .route("/api/v1/quizzes/{public_id}/analytics", get(quiz_analytics))
        .route(
            "/api/v1/quiz-assignments/{public_id}/overrides",
            get(list_overrides).post(upsert_override),
        )
}

#[derive(Debug, Deserialize)]
pub struct QuizAssignFilter {
    pub class_public_id: Option<String>,
}

#[derive(Debug, Serialize, FromRow)]
pub struct QuizAssignmentListDto {
    pub public_id: String,
    pub quiz_public_id: String,
    pub quiz_title: String,
    pub class_public_id: String,
    pub class_name: String,
    pub open_at: Option<chrono::DateTime<chrono::Utc>>,
    pub close_at: Option<chrono::DateTime<chrono::Utc>>,
    pub duration_minutes: u32,
    pub attempt_limit: u16,
    pub status: String,
    pub attempts_used: i64,
}

pub async fn list_quiz_assignments(
    State(state): State<AppState>,
    auth: AuthContext,
    Query(filter): Query<QuizAssignFilter>,
) -> AppResult<Json<ApiResponse<Vec<QuizAssignmentListDto>>>> {
    let is_teacher = auth
        .active_workspace_role
        .as_deref()
        .unwrap_or("")
        .eq_ignore_ascii_case("teacher");

    let class_filter = filter
        .class_public_id
        .as_deref()
        .filter(|s| is_valid_public_id(s));

    let rows = if is_teacher {
        sqlx::query_as::<_, QuizAssignmentListDto>(
            "SELECT qa.public_id, q.public_id AS quiz_public_id, q.title AS quiz_title,
                    c.public_id AS class_public_id, c.name AS class_name,
                    qa.open_at, qa.close_at, qa.duration_minutes, qa.attempt_limit, qa.status,
                    (SELECT COUNT(*) FROM quiz_attempts atp WHERE atp.quiz_assignment_id = qa.id) AS attempts_used
             FROM quiz_assignments qa
             JOIN quizzes q ON q.id = qa.quiz_id
             JOIN classes c ON c.id = qa.class_id
             LEFT JOIN class_members cm ON cm.class_id = c.id AND cm.user_id = ? AND cm.status = 'ACTIVE' AND cm.role IN ('OWNER','TEACHER','ASSISTANT')
             WHERE (c.owner_teacher_id = ? OR cm.id IS NOT NULL)
               AND (? IS NULL OR c.public_id = ?)
             ORDER BY qa.created_at DESC LIMIT 200",
        )
        .bind(auth.user_id)
        .bind(auth.user_id)
        .bind(class_filter)
        .bind(class_filter)
        .fetch_all(&state.db)
        .await?
    } else {
        sqlx::query_as::<_, QuizAssignmentListDto>(
            "SELECT qa.public_id, q.public_id AS quiz_public_id, q.title AS quiz_title,
                    c.public_id AS class_public_id, c.name AS class_name,
                    COALESCE(qso.open_at, qa.open_at) AS open_at,
                    COALESCE(qso.close_at, qa.close_at) AS close_at,
                    COALESCE(qso.duration_minutes, qa.duration_minutes) AS duration_minutes,
                    COALESCE(qso.attempt_limit, qa.attempt_limit) AS attempt_limit,
                    qa.status,
                    (SELECT COUNT(*) FROM quiz_attempts atp WHERE atp.quiz_assignment_id = qa.id AND atp.student_id = ?) AS attempts_used
             FROM quiz_assignments qa
             JOIN quizzes q ON q.id = qa.quiz_id
             JOIN classes c ON c.id = qa.class_id
             JOIN class_members cm ON cm.class_id = c.id AND cm.user_id = ? AND cm.role = 'STUDENT' AND cm.status = 'ACTIVE'
             LEFT JOIN quiz_student_overrides qso ON qso.quiz_assignment_id = qa.id AND qso.student_id = ?
             WHERE qa.status IN ('PUBLISHED', 'ACTIVE') AND c.status = 'ACTIVE'
               AND (? IS NULL OR c.public_id = ?)
             ORDER BY qa.created_at DESC LIMIT 200",
        )
        .bind(auth.user_id)
        .bind(auth.user_id)
        .bind(auth.user_id)
        .bind(class_filter)
        .bind(class_filter)
        .fetch_all(&state.db)
        .await?
    };

    Ok(Json(ApiResponse::ok(rows)))
}

#[derive(Debug, FromRow)]
pub(super) struct ResultAccess {
    show_score_policy: String,
    show_answer_policy: String,
    assignment_status: String,
    effective_close_at: Option<DateTime<Utc>>,
    graded_at: Option<DateTime<Utc>>,
    has_ungraded_questions: bool,
}

impl ResultAccess {
    pub(super) async fn for_attempt(tx: &mut Transaction<'_, MySql>, id: u64) -> AppResult<Self> {
        let access = sqlx::query_as::<_, Self>(
            "SELECT qas.show_score_policy, qas.show_answer_policy, qas.status AS assignment_status,
                    COALESCE(qso.close_at, qas.close_at) AS effective_close_at, qa.graded_at,
                    EXISTS(SELECT 1 FROM attempt_questions aq
                           WHERE aq.quiz_attempt_id = qa.id AND aq.earned_score IS NULL) AS has_ungraded_questions
             FROM quiz_attempts qa
             JOIN quiz_assignments qas ON qas.id = qa.quiz_assignment_id
             LEFT JOIN quiz_student_overrides qso ON qso.quiz_assignment_id = qas.id AND qso.student_id = qa.student_id
             WHERE qa.id = ?",
        )
        .bind(id)
        .fetch_one(&mut **tx)
        .await?;
        Ok(access)
    }

    pub(super) fn can_show_score(&self, status: &str) -> bool {
        !self.has_ungraded_questions && self.released(&self.show_score_policy, status)
    }

    fn can_show_answers(&self, status: &str) -> bool {
        self.released(&self.show_answer_policy, status)
    }

    fn released(&self, policy: &str, status: &str) -> bool {
        if !matches!(
            status,
            "SUBMITTED" | "TIMED_OUT" | "GRADED" | "EXPIRED_SUBMITTED"
        ) {
            return false;
        }
        match policy {
            "IMMEDIATELY" | "AFTER_SUBMIT" => true,
            "AFTER_CLOSE" => {
                self.assignment_status == "CLOSED"
                    || self
                        .effective_close_at
                        .is_some_and(|close| Utc::now() > close)
            }
            "TEACHER_PUBLISH" => status == "GRADED" || self.graded_at.is_some(),
            _ => false,
        }
    }
}

#[derive(Debug, Serialize, FromRow)]
pub struct MyAttemptDto {
    pub public_id: String,
    pub assignment_public_id: String,
    #[serde(skip_serializing)]
    pub class_public_id: String,
    pub quiz_title: String,
    pub class_name: String,
    pub attempt_number: u16,
    pub status: String,
    pub started_at: chrono::DateTime<chrono::Utc>,
    pub submitted_at: Option<chrono::DateTime<chrono::Utc>>,
    pub final_score: Option<Decimal>,
}

pub async fn list_my_attempts(
    State(state): State<AppState>,
    auth: AuthContext,
) -> AppResult<Json<ApiResponse<Vec<MyAttemptDto>>>> {
    let attempts = load_student_attempt_results(&state.db, auth.user_id).await?;
    Ok(Json(ApiResponse::ok(attempts)))
}

pub(crate) async fn load_student_attempt_results(
    db: &MySqlPool,
    user_id: u64,
) -> AppResult<Vec<MyAttemptDto>> {
    #[derive(FromRow)]
    struct AttemptRecord {
        #[sqlx(flatten)]
        attempt: MyAttemptDto,
        #[sqlx(flatten)]
        access: ResultAccess,
    }

    let rows = sqlx::query_as::<_, AttemptRecord>(
        "SELECT qa.public_id, qas.public_id AS assignment_public_id, q.title AS quiz_title,
                c.public_id AS class_public_id, c.name AS class_name,
                qa.attempt_number, qa.status, qa.started_at, qa.submitted_at, qa.final_score,
                qas.show_score_policy, qas.show_answer_policy, qas.status AS assignment_status,
                COALESCE(qso.close_at, qas.close_at) AS effective_close_at, qa.graded_at,
                EXISTS(SELECT 1 FROM attempt_questions aq
                       WHERE aq.quiz_attempt_id = qa.id AND aq.earned_score IS NULL) AS has_ungraded_questions
         FROM quiz_attempts qa
         JOIN quiz_assignments qas ON qas.id = qa.quiz_assignment_id
         JOIN quizzes q ON q.id = qas.quiz_id
         JOIN classes c ON c.id = qas.class_id
         LEFT JOIN quiz_student_overrides qso ON qso.quiz_assignment_id = qas.id AND qso.student_id = qa.student_id
         WHERE qa.student_id = ?
         ORDER BY qa.created_at DESC, qa.id DESC LIMIT 100",
    )
    .bind(user_id)
    .fetch_all(db)
    .await?;
    Ok(rows
        .into_iter()
        .map(|mut row| {
            if !row.access.can_show_score(&row.attempt.status) {
                row.attempt.final_score = None;
            }
            row.attempt
        })
        .collect())
}

pub async fn review_attempt(
    State(state): State<AppState>,
    auth: AuthContext,
    Path(attempt_pub): Path<String>,
) -> AppResult<Json<ApiResponse<Value>>> {
    if !is_valid_public_id(&attempt_pub) {
        return Err(AppError::NotFound("Không tìm thấy bài làm.".to_string()));
    }

    #[derive(FromRow)]
    struct AttemptMeta {
        id: u64,
        student_id: u64,
        staff_can_review: bool,
        status: String,
        final_score: Decimal,
        #[sqlx(flatten)]
        access: ResultAccess,
        quiz_title: String,
    }

    let meta = sqlx::query_as::<_, AttemptMeta>(
        "SELECT qa.id, qa.student_id, qa.status, qa.final_score, q.title AS quiz_title,
                ((c.workspace_id IS NULL OR c.workspace_id = ?)
                  AND (c.owner_teacher_id = ? OR EXISTS (SELECT 1 FROM class_members cm WHERE cm.class_id = c.id
                       AND cm.user_id = ? AND cm.status = 'ACTIVE' AND cm.role IN ('OWNER','TEACHER','ASSISTANT'))))
                AS staff_can_review,
                qas.show_score_policy, qas.show_answer_policy, qas.status AS assignment_status,
                COALESCE(qso.close_at, qas.close_at) AS effective_close_at, qa.graded_at,
                EXISTS(SELECT 1 FROM attempt_questions aq
                       WHERE aq.quiz_attempt_id = qa.id AND aq.earned_score IS NULL) AS has_ungraded_questions
         FROM quiz_attempts qa
         JOIN quiz_assignments qas ON qas.id = qa.quiz_assignment_id
         JOIN quizzes q ON q.id = qas.quiz_id
         JOIN classes c ON c.id = qas.class_id
         LEFT JOIN quiz_student_overrides qso ON qso.quiz_assignment_id = qas.id AND qso.student_id = qa.student_id
         WHERE qa.public_id = ? LIMIT 1",
    )
    .bind(auth.active_workspace_id)
    .bind(auth.user_id)
    .bind(auth.user_id)
    .bind(&attempt_pub)
    .fetch_optional(&state.db)
    .await?
    .ok_or_else(|| AppError::NotFound("Không tìm thấy bài làm.".to_string()))?;

    let is_teacher =
        (auth.require_role("teacher").is_ok() && meta.staff_can_review) || auth.is_admin();
    if !is_teacher && meta.student_id != auth.user_id {
        return Err(AppError::Forbidden(
            "Bạn không có quyền xem bài làm này.".to_string(),
        ));
    }

    let finalized = meta.status != "IN_PROGRESS";
    let show_score = finalized && (is_teacher || meta.access.can_show_score(&meta.status));
    let show_answers = finalized && (is_teacher || meta.access.can_show_answers(&meta.status));

    #[derive(FromRow)]
    struct QRow {
        display_order: u32,
        question_type: String,
        question_content_snapshot: String,
        score: Decimal,
        options_snapshot: Option<sqlx::types::Json<Value>>,
        student_answer: Option<sqlx::types::Json<Value>>,
        is_correct: Option<i8>,
        awarded_score: Option<Decimal>,
        attempt_question_group_id: Option<u64>,
        blank_number: Option<u32>,
        teacher_comment: Option<String>,
    }

    let qrows = sqlx::query_as::<_, QRow>(
        "SELECT display_order, question_type, content AS question_content_snapshot, score, options_snapshot,
                student_answer, is_correct, earned_score AS awarded_score, attempt_question_group_id,
                blank_number, teacher_comment
         FROM attempt_questions WHERE quiz_attempt_id = ? ORDER BY display_order ASC",
    )
    .bind(meta.id)
    .fetch_all(&state.db)
    .await?;
    let groups = super::attempt_groups(&state.db, meta.id).await?;

    let items: Vec<Value> = qrows
        .into_iter()
        .map(|q| {
            let options = super::snapshot_options(
                q.options_snapshot.as_ref().map(|j| &j.0),
                &attempt_pub,
                q.display_order,
            );
            let student_answer = q
                .student_answer
                .map(|j| super::present_answer(j.0, &q.question_type, &options));
            json!({
                "display_order": q.display_order,
                "question_type": q.question_type,
                "content": q.question_content_snapshot,
                "group": q.attempt_question_group_id.and_then(|id| groups.get(&id)).map(super::StoredAttemptGroup::dto),
                "blank_number": q.blank_number,
                "max_score": q.score,
                "options": super::visible_options(&q.question_type, &options, show_answers),
                "student_answer": student_answer,
                "is_correct": if show_answers { q.is_correct.map(|v| v == 1) } else { None },
                "awarded_score": if show_score && show_answers { q.awarded_score } else { None },
                "teacher_comment": if show_score && show_answers { q.teacher_comment } else { None },
            })
        })
        .collect();

    Ok(Json(ApiResponse::ok(json!({
        "attempt_public_id": attempt_pub,
        "quiz_title": meta.quiz_title,
        "status": meta.status,
        "final_score": if show_score { Some(meta.final_score) } else { None },
        "show_score": show_score,
        "show_answers": show_answers,
        "questions": items
    }))))
}

pub async fn quiz_analytics(
    State(state): State<AppState>,
    auth: AuthContext,
    Path(public_id): Path<String>,
) -> AppResult<Json<ApiResponse<Value>>> {
    auth.require_role("teacher")?;
    if !is_valid_public_id(&public_id) {
        return Err(AppError::NotFound("Không tìm thấy đề thi.".to_string()));
    }

    #[derive(FromRow)]
    struct QuizMeta {
        id: u64,
        title: String,
        total_score: Decimal,
    }
    let quiz = sqlx::query_as::<_, QuizMeta>(
        "SELECT id, title, total_score FROM quizzes WHERE public_id = ? AND owner_teacher_id = ? LIMIT 1",
    )
    .bind(&public_id)
    .bind(auth.user_id)
    .fetch_optional(&state.db)
    .await?
    .ok_or_else(|| AppError::NotFound("Không tìm thấy đề thi hoặc bạn không sở hữu đề thi.".to_string()))?;

    let attempts = sqlx::query_scalar::<_, Decimal>(
        "SELECT qa.final_score
         FROM quiz_attempts qa
         JOIN quiz_assignments qas ON qas.id = qa.quiz_assignment_id
         WHERE qas.quiz_id = ? AND qa.status IN ('SUBMITTED', 'GRADED', 'TIMED_OUT', 'EXPIRED_SUBMITTED')",
    )
    .bind(quiz.id)
    .fetch_all(&state.db)
    .await?;

    let count = attempts.len();
    let max_total_f: f64 = quiz
        .total_score
        .to_string()
        .parse::<f64>()
        .unwrap_or(10.0)
        .max(0.01);
    let mut sum = 0.0f64;
    let mut max_s = 0.0f64;
    let mut min_s = if count > 0 { f64::MAX } else { 0.0 };
    let mut buckets = [0usize; 5]; // <40%, 40-59%, 60-74%, 75-89%, 90-100%

    for score_dec in &attempts {
        let s: f64 = score_dec.to_string().parse().unwrap_or(0.0);
        sum += s;
        if s > max_s {
            max_s = s;
        }
        if s < min_s {
            min_s = s;
        }
        let pct = (s / max_total_f) * 100.0;
        let idx = if pct < 40.0 {
            0
        } else if pct < 60.0 {
            1
        } else if pct < 75.0 {
            2
        } else if pct < 90.0 {
            3
        } else {
            4
        };
        buckets[idx] += 1;
    }

    #[derive(FromRow)]
    struct QStatRow {
        original_question_id: u64,
        quiz_order: Option<u32>,
        question_content_snapshot: String,
        is_correct: Option<i8>,
    }
    let qstats = sqlx::query_as::<_, QStatRow>(
        "SELECT aq.original_question_id, qq.sort_order AS quiz_order,
                aq.content AS question_content_snapshot, aq.is_correct
         FROM attempt_questions aq
         JOIN quiz_attempts qa ON qa.id = aq.quiz_attempt_id
         JOIN quiz_assignments qas ON qas.id = qa.quiz_assignment_id
         LEFT JOIN quiz_questions qq ON qq.quiz_id = qas.quiz_id AND qq.question_id = aq.original_question_id
         WHERE qas.quiz_id = ? AND qa.status IN ('SUBMITTED', 'GRADED', 'TIMED_OUT', 'EXPIRED_SUBMITTED')",
    )
    .bind(quiz.id)
    .fetch_all(&state.db)
    .await?;

    let mut per_q: HashMap<(u64, String), (u32, usize, usize)> = HashMap::new();
    for r in qstats {
        let entry = per_q
            .entry((r.original_question_id, r.question_content_snapshot))
            .or_insert((r.quiz_order.unwrap_or(u32::MAX), 0, 0));
        entry.1 += 1;
        if r.is_correct == Some(1) {
            entry.2 += 1;
        }
    }
    let mut questions: Vec<_> = per_q.into_iter().collect();
    questions.sort_by(|(key_a, a), (key_b, b)| (a.0, key_a).cmp(&(b.0, key_b)));
    let question_breakdown: Vec<Value> = questions
        .into_iter()
        .enumerate()
        .map(|(index, ((_, text), (_, total, correct)))| {
            let rate = if total > 0 {
                ((correct as f64 / total as f64) * 1000.0).round() / 10.0
            } else {
                0.0
            };
            json!({
                "display_order": index + 1,
                "content": text,
                "answered_count": total,
                "correct_count": correct,
                "correct_rate_percent": rate
            })
        })
        .collect();

    #[derive(FromRow, Serialize)]
    struct AnalyticsAttempt {
        public_id: String,
        student_name: String,
        class_name: String,
        final_score: Decimal,
        status: String,
        has_written_answers: bool,
    }
    let recent_attempts = sqlx::query_as::<_, AnalyticsAttempt>(
        "SELECT qa.public_id, u.name AS student_name, c.name AS class_name, qa.final_score, qa.status,
                EXISTS(SELECT 1 FROM attempt_questions aq WHERE aq.quiz_attempt_id = qa.id
                    AND aq.question_type IN ('SHORT_ANSWER','ESSAY')) AS has_written_answers
         FROM quiz_attempts qa
         JOIN quiz_assignments qas ON qas.id = qa.quiz_assignment_id
         JOIN users u ON u.id = qa.student_id
         JOIN classes c ON c.id = qas.class_id
         WHERE qas.quiz_id = ? AND qa.status IN ('SUBMITTED', 'GRADED', 'TIMED_OUT')
           AND (c.workspace_id IS NULL OR c.workspace_id = ?)
           AND (c.owner_teacher_id = ? OR EXISTS (
               SELECT 1 FROM class_members cm WHERE cm.class_id = c.id AND cm.user_id = ?
                 AND cm.status = 'ACTIVE' AND cm.role IN ('OWNER','TEACHER','ASSISTANT')))
         ORDER BY qa.submitted_at DESC, qa.id DESC LIMIT 100",
    )
    .bind(quiz.id)
    .bind(auth.active_workspace_id)
    .bind(auth.user_id)
    .bind(auth.user_id)
    .fetch_all(&state.db)
    .await?;

    Ok(Json(ApiResponse::ok(json!({
        "quiz_public_id": public_id,
        "quiz_title": quiz.title,
        "total_score": quiz.total_score,
        "submitted_attempts": count,
        "average_score": if count > 0 { (sum / count as f64 * 100.0).round() / 100.0 } else { 0.0 },
        "highest_score": max_s,
        "lowest_score": min_s,
        "distribution": {
            "under_40": buckets[0],
            "from_40_to_59": buckets[1],
            "from_60_to_74": buckets[2],
            "from_75_to_89": buckets[3],
            "above_90": buckets[4]
        },
        "question_breakdown": question_breakdown,
        "recent_attempts": recent_attempts
    }))))
}

#[derive(Debug, Serialize, FromRow)]
pub struct OverrideDto {
    pub student_public_id: String,
    pub student_name: String,
    pub open_at: Option<chrono::DateTime<chrono::Utc>>,
    pub close_at: Option<chrono::DateTime<chrono::Utc>>,
    pub duration_minutes: Option<u32>,
    pub attempt_limit: Option<u16>,
    pub reason: Option<String>,
}

pub async fn list_overrides(
    State(state): State<AppState>,
    auth: AuthContext,
    Path(assign_pub): Path<String>,
) -> AppResult<Json<ApiResponse<Vec<OverrideDto>>>> {
    auth.require_role("teacher")?;
    if !is_valid_public_id(&assign_pub) {
        return Err(AppError::NotFound(
            "Không tìm thấy bài giao đề.".to_string(),
        ));
    }
    let qa_id: u64 = sqlx::query_scalar(
        "SELECT qa.id FROM quiz_assignments qa
         JOIN classes c ON c.id = qa.class_id
         WHERE qa.public_id = ? AND c.owner_teacher_id = ? LIMIT 1",
    )
    .bind(&assign_pub)
    .bind(auth.user_id)
    .fetch_optional(&state.db)
    .await?
    .ok_or_else(|| {
        AppError::Forbidden("Không tìm thấy hoặc không có quyền với bài giao này.".to_string())
    })?;

    let rows = sqlx::query_as::<_, OverrideDto>(
        "SELECT u.public_id AS student_public_id, u.name AS student_name,
                qso.open_at, qso.close_at, qso.duration_minutes, qso.attempt_limit, qso.reason
         FROM quiz_student_overrides qso
         JOIN users u ON u.id = qso.student_id
         WHERE qso.quiz_assignment_id = ?
         ORDER BY u.name ASC",
    )
    .bind(qa_id)
    .fetch_all(&state.db)
    .await?;

    Ok(Json(ApiResponse::ok(rows)))
}

#[derive(Debug, Deserialize)]
pub struct UpsertOverrideRequest {
    pub student_public_id: String,
    pub open_at: Option<chrono::DateTime<chrono::Utc>>,
    pub close_at: Option<chrono::DateTime<chrono::Utc>>,
    pub duration_minutes: Option<u32>,
    pub attempt_limit: Option<u16>,
    pub reason: Option<String>,
}

pub async fn upsert_override(
    State(state): State<AppState>,
    auth: AuthContext,
    Path(assign_pub): Path<String>,
    Json(payload): Json<UpsertOverrideRequest>,
) -> AppResult<Json<ApiResponse<Value>>> {
    auth.require_role("teacher")?;
    if !is_valid_public_id(&assign_pub) || !is_valid_public_id(&payload.student_public_id) {
        return Err(AppError::Validation(
            "Mã bài giao hoặc học sinh không hợp lệ.".to_string(),
        ));
    }
    let qa_id: u64 = sqlx::query_scalar(
        "SELECT qa.id FROM quiz_assignments qa
         JOIN classes c ON c.id = qa.class_id
         WHERE qa.public_id = ? AND c.owner_teacher_id = ? LIMIT 1",
    )
    .bind(&assign_pub)
    .bind(auth.user_id)
    .fetch_optional(&state.db)
    .await?
    .ok_or_else(|| {
        AppError::Forbidden("Không tìm thấy hoặc không có quyền với bài giao này.".to_string())
    })?;

    let student_id: u64 = sqlx::query_scalar("SELECT id FROM users WHERE public_id = ? LIMIT 1")
        .bind(&payload.student_public_id)
        .fetch_optional(&state.db)
        .await?
        .ok_or_else(|| AppError::NotFound("Không tìm thấy học sinh.".to_string()))?;

    sqlx::query(
        "INSERT INTO quiz_student_overrides
         (quiz_assignment_id, student_id, open_at, close_at, duration_minutes, attempt_limit, reason, created_at, updated_at)
         VALUES (?, ?, ?, ?, ?, ?, ?, NOW(), NOW())
         ON DUPLICATE KEY UPDATE
           open_at = VALUES(open_at), close_at = VALUES(close_at),
           duration_minutes = VALUES(duration_minutes), attempt_limit = VALUES(attempt_limit),
           reason = VALUES(reason), updated_at = NOW()",
    )
    .bind(qa_id)
    .bind(student_id)
    .bind(payload.open_at)
    .bind(payload.close_at)
    .bind(payload.duration_minutes)
    .bind(payload.attempt_limit)
    .bind(payload.reason.as_deref())
    .execute(&state.db)
    .await?;

    Ok(Json(ApiResponse::ok(json!({ "saved": true }))))
}

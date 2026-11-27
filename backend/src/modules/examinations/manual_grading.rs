use crate::app::AppState;
use crate::error::{AppError, AppResult};
use crate::modules::auth::AuthContext;
use crate::security::audit::record_audit;
use crate::shared::{ApiResponse, is_valid_public_id};
use axum::Json;
use axum::extract::{Path, State};
use rust_decimal::Decimal;
use serde::Deserialize;
use serde_json::{Value, json};
use sqlx::FromRow;
use std::collections::HashSet;

#[derive(Deserialize)]
pub(super) struct ManualGrade {
    grades: Vec<QuestionGrade>,
}

#[derive(Deserialize)]
struct QuestionGrade {
    display_order: u32,
    score: Decimal,
    comment: Option<String>,
}

#[derive(FromRow)]
struct GradingAttempt {
    id: u64,
    status: String,
}

pub(super) async fn grade(
    State(state): State<AppState>,
    auth: AuthContext,
    Path(public_id): Path<String>,
    Json(payload): Json<ManualGrade>,
) -> AppResult<Json<ApiResponse<Value>>> {
    auth.require_role("teacher")?;
    if !is_valid_public_id(&public_id) {
        return Err(AppError::NotFound("Không tìm thấy lượt làm bài.".into()));
    }
    if payload.grades.is_empty() || payload.grades.len() > 200 {
        return Err(AppError::Validation(
            "Cần gửi điểm cho từ 1 đến 200 câu.".into(),
        ));
    }
    let mut numbers = HashSet::new();
    for item in &payload.grades {
        if item.display_order == 0
            || !numbers.insert(item.display_order)
            || item.score < Decimal::ZERO
            || item
                .comment
                .as_deref()
                .is_some_and(|comment| comment.chars().count() > 5000)
        {
            return Err(AppError::Validation(
                "Số câu, điểm hoặc nhận xét không hợp lệ.".into(),
            ));
        }
    }

    let mut tx = state.db.begin().await?;
    let attempt = sqlx::query_as::<_, GradingAttempt>(
        "SELECT qa.id, qa.status FROM quiz_attempts qa
         JOIN quiz_assignments qas ON qas.id = qa.quiz_assignment_id
         JOIN classes c ON c.id = qas.class_id
         WHERE qa.public_id = ? AND (c.workspace_id IS NULL OR c.workspace_id = ?)
           AND (c.owner_teacher_id = ? OR EXISTS (SELECT 1 FROM class_members cm WHERE cm.class_id = c.id
                AND cm.user_id = ? AND cm.status = 'ACTIVE' AND cm.role IN ('OWNER','TEACHER','ASSISTANT')))
         FOR UPDATE OF qa",
    )
    .bind(&public_id).bind(auth.active_workspace_id).bind(auth.user_id).bind(auth.user_id)
    .fetch_optional(&mut *tx).await?.ok_or_else(|| AppError::NotFound("Không tìm thấy lượt làm bài được phép chấm.".into()))?;
    if !matches!(
        attempt.status.as_str(),
        "SUBMITTED" | "TIMED_OUT" | "GRADED" | "EXPIRED_SUBMITTED"
    ) {
        return Err(AppError::Conflict("Học sinh chưa nộp bài.".into()));
    }
    for item in &payload.grades {
        let question: Option<(u64, Decimal, String)> = sqlx::query_as(
            "SELECT id, score, question_type FROM attempt_questions WHERE quiz_attempt_id = ? AND display_order = ?",
        )
        .bind(attempt.id).bind(item.display_order).fetch_optional(&mut *tx).await?;
        let (question_id, max_score, question_type) = question
            .ok_or_else(|| AppError::Validation("Câu hỏi không thuộc lượt làm bài.".into()))?;
        if !super::needs_manual_grade(&question_type) || item.score > max_score {
            return Err(AppError::Validation(
                "Chỉ chấm câu trả lời ngắn hoặc tự luận trong thang điểm đã giao.".into(),
            ));
        }
        sqlx::query("UPDATE attempt_questions SET earned_score = ?, is_correct = ?, teacher_comment = ?, updated_at = NOW() WHERE id = ?")
            .bind(item.score).bind(item.score >= max_score).bind(item.comment.as_deref()).bind(question_id)
            .execute(&mut *tx).await?;
    }
    let (total, manual, pending): (Decimal, Decimal, bool) = sqlx::query_as(
        "SELECT COALESCE(SUM(earned_score), 0),
                COALESCE(SUM(IF(question_type IN ('ESSAY','SHORT_ANSWER'), earned_score, 0)), 0),
                EXISTS(SELECT 1 FROM attempt_questions WHERE quiz_attempt_id = ? AND earned_score IS NULL)
         FROM attempt_questions WHERE quiz_attempt_id = ?",
    )
    .bind(attempt.id).bind(attempt.id).fetch_one(&mut *tx).await?;
    let status = if pending {
        if matches!(attempt.status.as_str(), "TIMED_OUT" | "EXPIRED_SUBMITTED") {
            attempt.status.as_str()
        } else {
            "SUBMITTED"
        }
    } else {
        "GRADED"
    };
    sqlx::query(
        "UPDATE quiz_attempts SET status = ?, manual_score = ?, final_score = ?, graded_by = ?,
               graded_at = IF(?, NULL, NOW()), updated_at = NOW() WHERE id = ?",
    )
    .bind(status)
    .bind(manual)
    .bind(total)
    .bind(auth.user_id)
    .bind(pending)
    .bind(attempt.id)
    .execute(&mut *tx)
    .await?;
    tx.commit().await?;
    record_audit(
        &state.db,
        Some(auth.user_id),
        "ATTEMPT_MANUAL_GRADE",
        Some("QuizAttempt"),
        Some(attempt.id),
        json!({"graded_questions": payload.grades.len(), "final_score": total, "pending": pending}),
        None,
        None,
    )
    .await;
    Ok(Json(ApiResponse::ok(
        json!({"public_id":public_id,"status":status,"final_score":total,"pending":pending}),
    )))
}

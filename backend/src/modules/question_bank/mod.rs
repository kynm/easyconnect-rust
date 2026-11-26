use crate::app::AppState;
use crate::error::{AppError, AppResult};
use crate::modules::auth::AuthContext;
use crate::shared::{ApiResponse, is_valid_public_id, new_public_id};
use axum::extract::{Path, Query, State};
use axum::routing::{delete, get};
use axum::{Json, Router};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use utoipa::ToSchema;
use validator::Validate;

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/api/v1/question-banks", get(list_banks).post(create_bank))
        .route(
            "/api/v1/questions",
            get(list_questions).post(create_question),
        )
        .route("/api/v1/questions/{public_id}", delete(delete_question))
}

#[derive(Debug, Serialize, FromRow, ToSchema)]
pub struct QuestionBankDto {
    pub public_id: String,
    pub name: String,
    pub subject: Option<String>,
    pub grade: Option<String>,
    pub description: Option<String>,
}

#[utoipa::path(get, path = "/api/v1/question-banks", responses((status = 200, body = ApiResponse<Vec<QuestionBankDto>>)))]
pub async fn list_banks(
    State(state): State<AppState>,
    auth: AuthContext,
) -> AppResult<Json<ApiResponse<Vec<QuestionBankDto>>>> {
    auth.require_role("teacher")?;
    let rows = sqlx::query_as::<_, QuestionBankDto>(
        "SELECT public_id, name, subject, grade, description
         FROM question_banks
         WHERE owner_teacher_id = ?
           AND (? IS NULL OR workspace_id = ? OR workspace_id IS NULL)
         ORDER BY created_at DESC",
    )
    .bind(auth.user_id)
    .bind(auth.active_workspace_id)
    .bind(auth.active_workspace_id)
    .fetch_all(&state.db)
    .await?;

    Ok(Json(ApiResponse::ok(rows)))
}

#[derive(Debug, Deserialize, Validate, ToSchema)]
pub struct CreateBankRequest {
    #[validate(length(min = 2, max = 200))]
    pub name: String,
    pub subject: Option<String>,
    pub grade: Option<String>,
    pub description: Option<String>,
}

#[utoipa::path(post, path = "/api/v1/question-banks", request_body = CreateBankRequest, responses((status = 200, body = ApiResponse<QuestionBankDto>)))]
pub async fn create_bank(
    State(state): State<AppState>,
    auth: AuthContext,
    Json(payload): Json<CreateBankRequest>,
) -> AppResult<Json<ApiResponse<QuestionBankDto>>> {
    auth.require_role("teacher")?;
    payload
        .validate()
        .map_err(|e| AppError::Validation(e.to_string()))?;

    let public_id = new_public_id();
    sqlx::query(
        "INSERT INTO question_banks (public_id, owner_teacher_id, workspace_id, name, subject, grade, description, created_at, updated_at)
         VALUES (?, ?, ?, ?, ?, ?, ?, NOW(), NOW())",
    )
    .bind(&public_id)
    .bind(auth.user_id)
    .bind(auth.active_workspace_id)
    .bind(payload.name.trim())
    .bind(payload.subject.as_deref())
    .bind(payload.grade.as_deref())
    .bind(payload.description.as_deref())
    .execute(&state.db)
    .await?;

    Ok(Json(ApiResponse::ok(QuestionBankDto {
        public_id,
        name: payload.name.trim().to_string(),
        subject: payload.subject,
        grade: payload.grade,
        description: payload.description,
    })))
}

#[derive(Debug, Deserialize)]
pub struct QuestionFilterQuery {
    pub bank_public_id: Option<String>,
    pub difficulty: Option<String>,
    pub limit: Option<i64>,
}

#[derive(Debug, Serialize, FromRow, ToSchema)]
pub struct QuestionDto {
    pub public_id: String,
    #[sqlx(rename = "type")]
    pub question_type: String,
    pub content: String,
    pub explanation: Option<String>,
    pub default_score: Decimal,
    pub subject: Option<String>,
    pub grade: Option<String>,
    pub difficulty: String,
}

#[utoipa::path(get, path = "/api/v1/questions", responses((status = 200, body = ApiResponse<Vec<QuestionDto>>)))]
pub async fn list_questions(
    State(state): State<AppState>,
    auth: AuthContext,
    Query(filter): Query<QuestionFilterQuery>,
) -> AppResult<Json<ApiResponse<Vec<QuestionDto>>>> {
    auth.require_role("teacher")?;
    let limit = filter.limit.unwrap_or(50).clamp(1, 200);

    let bank_id: Option<u64> = if let Some(ref bank_pub) = filter.bank_public_id {
        if !is_valid_public_id(bank_pub) {
            return Err(AppError::Validation(
                "bank_public_id không hợp lệ.".to_string(),
            ));
        }
        sqlx::query_scalar(
            "SELECT id FROM question_banks WHERE public_id = ? AND owner_teacher_id = ? LIMIT 1",
        )
        .bind(bank_pub)
        .bind(auth.user_id)
        .fetch_optional(&state.db)
        .await?
    } else {
        None
    };

    let rows = sqlx::query_as::<_, QuestionDto>(
        "SELECT public_id, type, content, explanation, default_score, subject, grade, difficulty
         FROM questions
         WHERE owner_teacher_id = ?
           AND (? IS NULL OR workspace_id = ? OR workspace_id IS NULL)
           AND (? IS NULL OR question_bank_id = ?)
           AND (? IS NULL OR difficulty = ?)
         ORDER BY created_at DESC
         LIMIT ?",
    )
    .bind(auth.user_id)
    .bind(auth.active_workspace_id)
    .bind(auth.active_workspace_id)
    .bind(bank_id)
    .bind(bank_id)
    .bind(filter.difficulty.as_deref())
    .bind(filter.difficulty.as_deref())
    .bind(limit)
    .fetch_all(&state.db)
    .await?;

    Ok(Json(ApiResponse::ok(rows)))
}

#[derive(Debug, Deserialize, Validate, ToSchema)]
pub struct OptionInput {
    #[validate(length(min = 1, max = 5000))]
    pub content: String,
    pub is_correct: bool,
}

#[derive(Debug, Deserialize, Validate, ToSchema)]
pub struct CreateQuestionRequest {
    pub bank_public_id: Option<String>,
    pub question_type: String,
    #[validate(length(min = 1, max = 20000))]
    pub content: String,
    pub explanation: Option<String>,
    pub default_score: Option<Decimal>,
    pub difficulty: Option<String>,
    pub options: Vec<OptionInput>,
}

#[utoipa::path(post, path = "/api/v1/questions", request_body = CreateQuestionRequest, responses((status = 200, body = ApiResponse<QuestionDto>)))]
pub async fn create_question(
    State(state): State<AppState>,
    auth: AuthContext,
    Json(payload): Json<CreateQuestionRequest>,
) -> AppResult<Json<ApiResponse<QuestionDto>>> {
    auth.require_role("teacher")?;
    payload
        .validate()
        .map_err(|e| AppError::Validation(e.to_string()))?;

    let q_type = payload.question_type.trim().to_ascii_uppercase();
    if !matches!(
        q_type.as_str(),
        "SINGLE_CHOICE" | "MULTIPLE_CHOICE" | "TRUE_FALSE" | "SHORT_ANSWER" | "ESSAY"
    ) {
        return Err(AppError::Validation(
            "Loại câu hỏi không hợp lệ.".to_string(),
        ));
    }
    if matches!(
        q_type.as_str(),
        "SINGLE_CHOICE" | "MULTIPLE_CHOICE" | "TRUE_FALSE"
    ) && (payload.options.len() < 2 || !payload.options.iter().any(|o| o.is_correct))
    {
        return Err(AppError::Validation(
            "Câu hỏi trắc nghiệm phải có ít nhất 2 phương án và ít nhất 1 đáp án đúng.".to_string(),
        ));
    }

    let bank_id: Option<u64> = if let Some(ref bank_pub) = payload.bank_public_id {
        if !is_valid_public_id(bank_pub) {
            return Err(AppError::Validation(
                "bank_public_id không hợp lệ.".to_string(),
            ));
        }
        let id = sqlx::query_scalar::<_, u64>(
            "SELECT id FROM question_banks WHERE public_id = ? AND owner_teacher_id = ? LIMIT 1",
        )
        .bind(bank_pub)
        .bind(auth.user_id)
        .fetch_optional(&state.db)
        .await?
        .ok_or_else(|| {
            AppError::Forbidden("Ngân hàng câu hỏi không thuộc quyền sở hữu của bạn.".to_string())
        })?;
        Some(id)
    } else {
        None
    };

    let default_score = payload
        .default_score
        .unwrap_or_else(|| Decimal::new(100, 2));
    let difficulty = payload
        .difficulty
        .as_deref()
        .unwrap_or("MEDIUM")
        .to_ascii_uppercase();
    let public_id = new_public_id();

    let mut tx = state.db.begin().await?;
    let res = sqlx::query(
        "INSERT INTO questions (public_id, owner_teacher_id, workspace_id, question_bank_id, type, content, explanation, default_score, difficulty, created_at, updated_at)
         VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, NOW(), NOW())",
    )
    .bind(&public_id)
    .bind(auth.user_id)
    .bind(auth.active_workspace_id)
    .bind(bank_id)
    .bind(&q_type)
    .bind(payload.content.trim())
    .bind(payload.explanation.as_deref())
    .bind(default_score)
    .bind(&difficulty)
    .execute(&mut *tx)
    .await?;
    let q_id = res.last_insert_id();

    for (idx, opt) in payload.options.iter().enumerate() {
        sqlx::query(
            "INSERT INTO question_options (question_id, content, is_correct, sort_order, created_at, updated_at)
             VALUES (?, ?, ?, ?, NOW(), NOW())",
        )
        .bind(q_id)
        .bind(opt.content.trim())
        .bind(i8::from(opt.is_correct))
        .bind((idx + 1) as u32)
        .execute(&mut *tx)
        .await?;
    }

    tx.commit().await?;

    Ok(Json(ApiResponse::ok(QuestionDto {
        public_id,
        question_type: q_type,
        content: payload.content.trim().to_string(),
        explanation: payload.explanation,
        default_score,
        subject: None,
        grade: None,
        difficulty,
    })))
}

#[utoipa::path(delete, path = "/api/v1/questions/{public_id}", responses((status = 200)))]
pub async fn delete_question(
    State(state): State<AppState>,
    auth: AuthContext,
    Path(public_id): Path<String>,
) -> AppResult<Json<ApiResponse<serde_json::Value>>> {
    auth.require_role("teacher")?;
    if !is_valid_public_id(&public_id) {
        return Err(AppError::NotFound("Không tìm thấy câu hỏi.".to_string()));
    }

    let mut tx = state.db.begin().await?;
    let q_id: Option<u64> = sqlx::query_scalar(
        "SELECT id FROM questions WHERE public_id = ? AND owner_teacher_id = ? FOR UPDATE",
    )
    .bind(&public_id)
    .bind(auth.user_id)
    .fetch_optional(&mut *tx)
    .await?;

    let q_id = q_id.ok_or_else(|| AppError::NotFound("Không tìm thấy câu hỏi.".to_string()))?;

    // EC-QUIZ-009: Reject deleting questions still referenced by fixed quizzes
    let used_count: i64 =
        sqlx::query_scalar("SELECT COUNT(*) FROM quiz_questions WHERE question_id = ?")
            .bind(q_id)
            .fetch_one(&mut *tx)
            .await?;
    if used_count > 0 {
        return Err(AppError::Conflict(
            "Câu hỏi đang được sử dụng trong đề kiểm tra nên không thể xóa.".to_string(),
        ));
    }

    sqlx::query("DELETE FROM question_options WHERE question_id = ?")
        .bind(q_id)
        .execute(&mut *tx)
        .await?;
    sqlx::query("DELETE FROM questions WHERE id = ?")
        .bind(q_id)
        .execute(&mut *tx)
        .await?;
    tx.commit().await?;

    Ok(Json(ApiResponse::ok(
        serde_json::json!({ "deleted": true }),
    )))
}

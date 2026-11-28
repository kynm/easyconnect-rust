use crate::app::AppState;
use crate::error::{AppError, AppResult};
use crate::modules::auth::AuthContext;
use crate::shared::{ApiResponse, is_valid_public_id, new_public_id};
use axum::extract::{DefaultBodyLimit, Path, Query, State};
use axum::routing::{delete, get, post};
use axum::{Json, Router};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use sqlx::FromRow;
use std::collections::HashSet;
use utoipa::ToSchema;
use validator::Validate;

pub mod parser;

use axum::extract::Multipart;

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/api/v1/question-banks", get(list_banks).post(create_bank))
        .route(
            "/api/v1/question-groups",
            get(list_groups).post(create_group),
        )
        .route(
            "/api/v1/questions",
            get(list_questions).post(create_question),
        )
        .route("/api/v1/questions/{public_id}", delete(delete_question))
        .route(
            "/api/v1/exam-imports",
            get(list_exam_imports).post(stage_exam_import),
        )
        .route(
            "/api/v1/exam-imports/upload",
            post(upload_exam_import).layer(DefaultBodyLimit::max(21 * 1024 * 1024)),
        )
        .route(
            "/api/v1/exam-imports/{public_id}",
            get(show_exam_import)
                .put(update_exam_import)
                .delete(delete_exam_import_draft),
        )
        .route(
            "/api/v1/exam-imports/{public_id}/commit",
            post(commit_exam_import),
        )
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
        Some(
            sqlx::query_scalar(
                "SELECT id FROM question_banks WHERE public_id = ? AND owner_teacher_id = ?
             AND (workspace_id = ? OR workspace_id IS NULL) LIMIT 1",
            )
            .bind(bank_pub)
            .bind(auth.user_id)
            .bind(auth.active_workspace_id)
            .fetch_optional(&state.db)
            .await?
            .ok_or_else(|| AppError::NotFound("Không tìm thấy ngân hàng câu hỏi.".into()))?,
        )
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
    pub group_public_id: Option<String>,
    pub blank_number: Option<u32>,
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
        "SINGLE_CHOICE"
            | "MULTIPLE_CHOICE"
            | "TRUE_FALSE"
            | "SHORT_ANSWER"
            | "FILL_BLANK"
            | "ESSAY"
    ) {
        return Err(AppError::Validation(
            "Loại câu hỏi không hợp lệ.".to_string(),
        ));
    }
    let count = payload.options.len();
    let correct = payload
        .options
        .iter()
        .filter(|option| option.is_correct)
        .count();
    let valid_options = match q_type.as_str() {
        "SINGLE_CHOICE" => count >= 2 && correct == 1,
        "MULTIPLE_CHOICE" => count >= 2 && correct >= 1,
        "TRUE_FALSE" => count == 2 && correct == 1,
        "FILL_BLANK" => count >= 1,
        _ => count == 0,
    };
    if !valid_options
        || count > 20
        || payload.content.trim().is_empty()
        || payload
            .options
            .iter()
            .any(|option| option.content.trim().is_empty())
    {
        return Err(AppError::Validation(
            "Kiểm tra nội dung câu hỏi, số phương án và đáp án đúng.".into(),
        ));
    }

    let bank_id: Option<u64> = if let Some(ref bank_pub) = payload.bank_public_id {
        if !is_valid_public_id(bank_pub) {
            return Err(AppError::Validation(
                "bank_public_id không hợp lệ.".to_string(),
            ));
        }
        let id = sqlx::query_scalar::<_, u64>(
            "SELECT id FROM question_banks WHERE public_id = ? AND owner_teacher_id = ?
             AND (workspace_id = ? OR workspace_id IS NULL) LIMIT 1",
        )
        .bind(bank_pub)
        .bind(auth.user_id)
        .bind(auth.active_workspace_id)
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
    if default_score < Decimal::new(1, 2)
        || default_score > Decimal::new(99_999, 2)
        || default_score.normalize().scale() > 2
        || !matches!(difficulty.as_str(), "EASY" | "MEDIUM" | "HARD")
    {
        return Err(AppError::Validation(
            "Điểm hoặc mức độ câu hỏi không hợp lệ.".into(),
        ));
    }
    let public_id = new_public_id();

    let mut tx = state.db.begin().await?;
    let (group_id, group_order) = if let Some(group_public_id) = payload.group_public_id.as_deref()
    {
        if !is_valid_public_id(group_public_id) {
            return Err(AppError::NotFound("Không tìm thấy nhóm câu hỏi.".into()));
        }
        let (group_id, kind, content): (u64, String, String) = sqlx::query_as(
            "SELECT id, type, content FROM question_groups
             WHERE public_id = ? AND owner_teacher_id = ? AND (workspace_id = ? OR workspace_id IS NULL) FOR UPDATE",
        ).bind(group_public_id).bind(auth.user_id).bind(auth.active_workspace_id)
            .fetch_optional(&mut *tx).await?
            .ok_or_else(|| AppError::NotFound("Không tìm thấy nhóm câu hỏi.".into()))?;
        if kind == "CLOZE" {
            let tokens = extract_cloze_tokens(&content)
                .map_err(|_| AppError::Validation("Mã chỗ trống bị trùng.".into()))?;
            let blank = payload
                .blank_number
                .filter(|number| tokens.contains(number))
                .ok_or_else(|| {
                    AppError::Validation("Chọn chỗ trống có trong nội dung nhóm.".into())
                })?;
            let already_assigned: bool = sqlx::query_scalar(
                "SELECT EXISTS(SELECT 1 FROM questions WHERE question_group_id = ? AND blank_number = ?)",
            ).bind(group_id).bind(blank).fetch_one(&mut *tx).await?;
            if already_assigned {
                return Err(AppError::Conflict("Chỗ trống đã có câu hỏi.".into()));
            }
        } else if payload.blank_number.is_some() {
            return Err(AppError::Validation(
                "Số chỗ trống chỉ dùng cho nhóm điền khuyết.".into(),
            ));
        }
        let last_order: i64 = sqlx::query_scalar(
            "SELECT CAST(COALESCE(MAX(group_order), 0) AS SIGNED) FROM questions WHERE question_group_id = ?",
        )
        .bind(group_id)
        .fetch_one(&mut *tx)
        .await?;
        let next_order = u32::try_from(last_order + 1)
            .map_err(|_| AppError::Conflict("Nhóm câu hỏi đã đạt giới hạn.".into()))?;
        (Some(group_id), Some(next_order))
    } else if payload.blank_number.is_some() {
        return Err(AppError::Validation("Chọn nhóm cho chỗ trống.".into()));
    } else {
        (None, None)
    };
    let res = sqlx::query(
        "INSERT INTO questions (public_id, owner_teacher_id, workspace_id, question_bank_id, type, content, explanation, default_score, difficulty, question_group_id, group_order, blank_number, created_at, updated_at)
         VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, NOW(), NOW())",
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
    .bind(group_id)
    .bind(group_order)
    .bind(payload.blank_number)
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

    let bank = sqlx::query_scalar::<_, Option<u64>>(
        "SELECT question_bank_id FROM questions WHERE public_id = ? AND owner_teacher_id = ?
         AND (workspace_id = ? OR workspace_id IS NULL)",
    )
    .bind(&public_id)
    .bind(auth.user_id)
    .bind(auth.active_workspace_id)
    .fetch_optional(&state.db)
    .await?
    .ok_or_else(|| AppError::NotFound("Không tìm thấy câu hỏi.".into()))?;
    let mut tx = state.db.begin().await?;
    if let Some(bank) = bank {
        sqlx::query("SELECT id FROM question_banks WHERE id = ? FOR UPDATE")
            .bind(bank)
            .fetch_optional(&mut *tx)
            .await?;
    }
    let q_id: Option<u64> = sqlx::query_scalar(
        "SELECT id FROM questions WHERE public_id = ? AND owner_teacher_id = ?
         AND (workspace_id = ? OR workspace_id IS NULL) FOR UPDATE",
    )
    .bind(&public_id)
    .bind(auth.user_id)
    .bind(auth.active_workspace_id)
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
    if let Some(bank) = bank {
        crate::modules::examinations::quick::ensure_question_removable(
            &mut tx,
            bank,
            q_id,
            auth.user_id,
        )
        .await?;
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

#[derive(Debug, Serialize, FromRow, ToSchema)]
pub struct QuestionGroupDto {
    pub public_id: String,
    pub title: String,
    #[sqlx(rename = "type")]
    pub group_type: String,
    pub content: String,
}

pub async fn list_groups(
    State(state): State<AppState>,
    auth: AuthContext,
) -> AppResult<Json<ApiResponse<Vec<QuestionGroupDto>>>> {
    auth.require_role("teacher")?;
    let rows = sqlx::query_as::<_, QuestionGroupDto>(
        "SELECT public_id, title, type, content
         FROM question_groups
         WHERE owner_teacher_id = ?
           AND (? IS NULL OR workspace_id = ? OR workspace_id IS NULL)
         ORDER BY created_at DESC LIMIT 100",
    )
    .bind(auth.user_id)
    .bind(auth.active_workspace_id)
    .bind(auth.active_workspace_id)
    .fetch_all(&state.db)
    .await?;
    Ok(Json(ApiResponse::ok(rows)))
}

#[derive(Debug, Deserialize, Validate, ToSchema)]
pub struct CreateGroupRequest {
    #[validate(length(min = 2, max = 200))]
    pub title: String,
    /// "PASSAGE" or "CLOZE"
    pub group_type: String,
    #[validate(length(min = 1, max = 50000))]
    pub content: String,
    pub blank_numbers: Option<Vec<u32>>,
}

/// Extract unique integer `[[n]]` tokens from a Cloze passage (EC-QUIZ-008).
pub fn extract_cloze_tokens(content: &str) -> Result<Vec<u32>, &'static str> {
    let mut seen = HashSet::new();
    let mut tokens = Vec::new();
    let bytes = content.as_bytes();
    let mut i = 0;
    while i + 4 <= bytes.len() {
        if bytes[i] == b'[' && bytes[i + 1] == b'[' {
            let start = i + 2;
            let mut end = start;
            while end < bytes.len() && bytes[end].is_ascii_digit() {
                end += 1;
            }
            if end > start && end + 1 < bytes.len() && bytes[end] == b']' && bytes[end + 1] == b']'
            {
                if let Ok(num) = content[start..end].parse::<u32>() {
                    if !seen.insert(num) {
                        return Err("DUPLICATE_CLOZE_TOKEN");
                    }
                    tokens.push(num);
                }
                i = end + 2;
                continue;
            }
        }
        i += 1;
    }
    Ok(tokens)
}

pub async fn create_group(
    State(state): State<AppState>,
    auth: AuthContext,
    Json(payload): Json<CreateGroupRequest>,
) -> AppResult<Json<ApiResponse<QuestionGroupDto>>> {
    auth.require_role("teacher")?;
    payload
        .validate()
        .map_err(|e| AppError::Validation(e.to_string()))?;

    let g_type = payload.group_type.trim().to_ascii_uppercase();
    if g_type != "PASSAGE" && g_type != "CLOZE" {
        return Err(AppError::Validation(
            "Loại nhóm câu hỏi chỉ hỗ trợ PASSAGE hoặc CLOZE.".to_string(),
        ));
    }

    if g_type == "CLOZE" {
        let tokens = extract_cloze_tokens(&payload.content).map_err(|_| {
            AppError::Validation("Mã chỗ trống [[n]] trong đoạn Cloze bị trùng lặp.".to_string())
        })?;
        if tokens.is_empty() {
            return Err(AppError::Validation(
                "Nhóm Cloze bắt buộc phải có ít nhất một mã chỗ trống dạng [[1]].".to_string(),
            ));
        }
        if let Some(ref blanks) = payload.blank_numbers {
            let token_set: HashSet<u32> = tokens.into_iter().collect();
            let blank_set: HashSet<u32> = blanks.iter().copied().collect();
            if blank_set.len() != blanks.len() || token_set != blank_set {
                return Err(AppError::Validation(
                    "Danh sách blank_numbers phải ánh xạ 1-1 với các mã [[n]] trong nội dung."
                        .to_string(),
                ));
            }
        }
    }

    let public_id = new_public_id();
    sqlx::query(
        "INSERT INTO question_groups (public_id, owner_teacher_id, workspace_id, title, type, content, created_at, updated_at)
         VALUES (?, ?, ?, ?, ?, ?, NOW(), NOW())",
    )
    .bind(&public_id)
    .bind(auth.user_id)
    .bind(auth.active_workspace_id)
    .bind(payload.title.trim())
    .bind(&g_type)
    .bind(payload.content.trim())
    .execute(&state.db)
    .await?;

    Ok(Json(ApiResponse::ok(QuestionGroupDto {
        public_id,
        title: payload.title.trim().to_string(),
        group_type: g_type,
        content: payload.content.trim().to_string(),
    })))
}

#[derive(Debug, Serialize, FromRow, ToSchema)]
pub struct ExamImportSummaryDto {
    pub public_id: String,
    pub source_name: String,
    pub status: String,
    pub revision: u32,
}

pub async fn upload_exam_import(
    State(state): State<AppState>,
    auth: AuthContext,
    mut multipart: Multipart,
) -> AppResult<Json<ApiResponse<Value>>> {
    auth.require_role("teacher")?;
    let ws_id = auth.active_workspace_id.ok_or_else(|| {
        AppError::Forbidden("Không xác định được không gian làm việc hiện tại.".to_string())
    })?;

    let mut filename = String::from("exam.docx");
    let mut raw: Option<Vec<u8>> = None;
    while let Some(field) = multipart
        .next_field()
        .await
        .map_err(|e| AppError::Validation(format!("Multipart error: {e}")))?
    {
        if field.name() == Some("file") {
            if let Some(n) = field.file_name() {
                filename = n
                    .rsplit(['/', '\\'])
                    .next()
                    .unwrap_or("exam.docx")
                    .to_string();
            }
            let bytes = field
                .bytes()
                .await
                .map_err(|e| AppError::Validation(format!("Không đọc được tệp: {e}")))?;
            if bytes.len() > 20 * 1024 * 1024 {
                return Err(AppError::Validation(
                    "Tệp nhập đề tối đa 20 MiB.".to_string(),
                ));
            }
            raw = Some(bytes.to_vec());
        }
    }

    let bytes = raw.ok_or_else(|| AppError::Validation("Thiếu trường `file`.".to_string()))?;
    if !(1..=200).contains(&filename.trim().chars().count()) {
        return Err(AppError::Validation(
            "Tên tài liệu cần từ 1 đến 200 ký tự.".into(),
        ));
    }
    let (parsed, filename, source_hash, source_bytes) = tokio::task::spawn_blocking(move || {
        let mut parsed =
            parser::parse_exam_bytes(&filename, &bytes).map_err(AppError::Validation)?;
        for question in &mut parsed.questions {
            question.answer_verified = false;
        }
        Ok::<_, AppError>((
            parsed,
            filename,
            hex::encode(Sha256::digest(&bytes)),
            bytes.len() as u64,
        ))
    })
    .await
    .map_err(|error| AppError::Internal(error.into()))??;
    let public_id = new_public_id();

    let draft_json = json!({
        "quiz_title": parsed.title,
        "questions": parsed.questions,
        "warnings": parsed.warnings
    });
    let doc_json = json!({
        "source_name": filename,
        "source_format": parsed.source_format,
        "raw_paragraphs": parsed.raw_paragraphs
    });

    sqlx::query(
        "INSERT INTO exam_imports (public_id, workspace_id, owner_teacher_id, source_name, source_hash, source_bytes, document, draft, revision, status, created_at, updated_at)
         VALUES (?, ?, ?, ?, ?, ?, ?, ?, 1, 'DRAFT', NOW(), NOW())",
    )
    .bind(&public_id)
    .bind(ws_id)
    .bind(auth.user_id)
    .bind(&filename)
    .bind(&source_hash)
    .bind(source_bytes)
    .bind(sqlx::types::Json(&doc_json))
    .bind(sqlx::types::Json(&draft_json))
    .execute(&state.db)
    .await?;

    Ok(Json(ApiResponse::ok(json!({
        "public_id": public_id,
        "source_name": filename,
        "status": "DRAFT",
        "revision": 1,
        "draft": draft_json
    }))))
}

pub async fn show_exam_import(
    State(state): State<AppState>,
    auth: AuthContext,
    Path(public_id): Path<String>,
) -> AppResult<Json<ApiResponse<Value>>> {
    auth.require_role("teacher")?;
    if !is_valid_public_id(&public_id) {
        return Err(AppError::NotFound(
            "Không tìm thấy bản nhập đề.".to_string(),
        ));
    }
    #[derive(FromRow)]
    struct Row {
        public_id: String,
        source_name: String,
        status: String,
        revision: u32,
        draft: sqlx::types::Json<Value>,
        result: Option<sqlx::types::Json<Value>>,
    }
    let row = sqlx::query_as::<_, Row>(
        "SELECT public_id, source_name, status, revision, draft, result
         FROM exam_imports WHERE public_id = ? AND owner_teacher_id = ? AND workspace_id = ? AND status <> 'DELETED' LIMIT 1",
    )
    .bind(&public_id)
    .bind(auth.user_id)
    .bind(auth.active_workspace_id)
    .fetch_optional(&state.db)
    .await?
    .ok_or_else(|| AppError::NotFound("Không tìm thấy bản nhập đề.".to_string()))?;

    Ok(Json(ApiResponse::ok(json!({
        "public_id": row.public_id,
        "source_name": row.source_name,
        "status": row.status,
        "revision": row.revision,
        "draft": row.draft.0,
        "result": row.result.map(|j| j.0)
    }))))
}

#[derive(Debug, Deserialize)]
pub struct UpdateExamImportRequest {
    pub quiz_title: String,
    pub questions: Vec<StagedImportQuestion>,
    pub revision: Option<u32>,
}

pub async fn update_exam_import(
    State(state): State<AppState>,
    auth: AuthContext,
    Path(public_id): Path<String>,
    Json(payload): Json<UpdateExamImportRequest>,
) -> AppResult<Json<ApiResponse<ExamImportSummaryDto>>> {
    auth.require_role("teacher")?;
    if !is_valid_public_id(&public_id) {
        return Err(AppError::NotFound(
            "Không tìm thấy bản nhập đề.".to_string(),
        ));
    }
    let title = payload.quiz_title.trim();
    validate_draft(title, &payload.questions)?;
    let mut tx = state.db.begin().await?;
    let affected = sqlx::query(
        "UPDATE exam_imports
         SET draft = JSON_SET(draft, '$.quiz_title', ?, '$.questions', CAST(? AS JSON)),
             revision = revision + 1, updated_at = NOW()
         WHERE public_id = ? AND owner_teacher_id = ? AND workspace_id = ? AND status = 'DRAFT'
           AND (? IS NULL OR revision = ?)",
    )
    .bind(title)
    .bind(sqlx::types::Json(&payload.questions))
    .bind(&public_id)
    .bind(auth.user_id)
    .bind(auth.active_workspace_id)
    .bind(payload.revision)
    .bind(payload.revision)
    .execute(&mut *tx)
    .await?
    .rows_affected();

    if affected == 0 {
        return Err(AppError::Conflict(
            "Bản nháp đã thay đổi, đã chốt hoặc không tồn tại. Vui lòng tải lại.".to_string(),
        ));
    }

    let row = sqlx::query_as::<_, ExamImportSummaryDto>(
        "SELECT public_id, source_name, status, revision FROM exam_imports WHERE public_id = ? LIMIT 1",
    )
    .bind(&public_id)
    .fetch_one(&mut *tx)
    .await?;
    tx.commit().await?;

    Ok(Json(ApiResponse::ok(row)))
}

async fn delete_exam_import_draft(
    State(state): State<AppState>,
    auth: AuthContext,
    Path(public_id): Path<String>,
    Query(query): Query<DraftRevision>,
) -> AppResult<Json<ApiResponse<Value>>> {
    auth.require_role("teacher")?;
    if !is_valid_public_id(&public_id) {
        return Err(AppError::NotFound("Không tìm thấy bản nhập đề.".into()));
    }
    let updated = sqlx::query(
        "UPDATE exam_imports SET status = 'DELETED', draft = JSON_OBJECT(), document = JSON_OBJECT(),
               revision = revision + 1, updated_at = NOW()
         WHERE public_id = ? AND owner_teacher_id = ? AND workspace_id = ? AND status = 'DRAFT'
           AND (? IS NULL OR revision = ?)",
    )
    .bind(&public_id).bind(auth.user_id).bind(auth.active_workspace_id)
    .bind(query.revision).bind(query.revision).execute(&state.db).await?.rows_affected();
    if updated == 0 {
        return Err(AppError::Conflict(
            "Bản nháp đã thay đổi, đã chốt hoặc không tồn tại.".into(),
        ));
    }
    Ok(Json(ApiResponse::ok(
        json!({"public_id": public_id, "status": "DELETED"}),
    )))
}

pub async fn list_exam_imports(
    State(state): State<AppState>,
    auth: AuthContext,
) -> AppResult<Json<ApiResponse<Vec<ExamImportSummaryDto>>>> {
    auth.require_role("teacher")?;
    let rows = sqlx::query_as::<_, ExamImportSummaryDto>(
        "SELECT public_id, source_name, status, revision
         FROM exam_imports
         WHERE owner_teacher_id = ? AND workspace_id = ? AND status != 'DELETED'
         ORDER BY created_at DESC LIMIT 50",
    )
    .bind(auth.user_id)
    .bind(auth.active_workspace_id)
    .fetch_all(&state.db)
    .await?;
    Ok(Json(ApiResponse::ok(rows)))
}

#[derive(Debug, Deserialize, Serialize, Clone)]
pub struct StagedImportQuestion {
    pub content: String,
    pub question_type: String,
    pub score: Decimal,
    pub options: Vec<StagedImportOption>,
    /// EC-QUIZ-IMPORT-001: Must be explicitly confirmed by teacher before commit (never auto-guessed)
    pub answer_verified: bool,
}

#[derive(Debug, Deserialize, Serialize, Clone)]
pub struct StagedImportOption {
    pub content: String,
    pub is_correct: bool,
}

#[derive(Debug, Deserialize)]
pub struct StageExamImportRequest {
    pub source_name: String,
    pub quiz_title: String,
    pub questions: Vec<StagedImportQuestion>,
}

pub async fn stage_exam_import(
    State(state): State<AppState>,
    auth: AuthContext,
    Json(mut payload): Json<StageExamImportRequest>,
) -> AppResult<Json<ApiResponse<ExamImportSummaryDto>>> {
    auth.require_role("teacher")?;
    let ws_id = auth.active_workspace_id.ok_or_else(|| {
        AppError::Forbidden("Không xác định được không gian làm việc hiện tại.".to_string())
    })?;
    validate_draft(payload.quiz_title.trim(), &payload.questions)?;
    if !(1..=200).contains(&payload.source_name.trim().chars().count()) {
        return Err(AppError::Validation(
            "Tên tài liệu cần từ 1 đến 200 ký tự.".into(),
        ));
    }
    for question in &mut payload.questions {
        question.answer_verified = false;
    }

    let public_id = new_public_id();
    let draft_json = json!({
        "quiz_title": payload.quiz_title.trim(),
        "questions": payload.questions
    });
    let hash = hex::encode(Sha256::digest(draft_json.to_string().as_bytes()));

    sqlx::query(
        "INSERT INTO exam_imports (public_id, workspace_id, owner_teacher_id, source_name, source_hash, source_bytes, document, draft, revision, status, created_at, updated_at)
         VALUES (?, ?, ?, ?, ?, ?, ?, ?, 1, 'DRAFT', NOW(), NOW())",
    )
    .bind(&public_id)
    .bind(ws_id)
    .bind(auth.user_id)
    .bind(payload.source_name.trim())
    .bind(&hash)
    .bind(draft_json.to_string().len() as u64)
    .bind(sqlx::types::Json(json!({ "source_name": payload.source_name.trim() })))
    .bind(sqlx::types::Json(&draft_json))
    .execute(&state.db)
    .await?;

    Ok(Json(ApiResponse::ok(ExamImportSummaryDto {
        public_id,
        source_name: payload.source_name.trim().to_string(),
        status: "DRAFT".to_string(),
        revision: 1,
    })))
}

#[derive(Deserialize)]
pub struct DraftRevision {
    revision: Option<u32>,
}

fn validate_draft(title: &str, questions: &[StagedImportQuestion]) -> AppResult<()> {
    if !(1..=200).contains(&title.chars().count()) || !(1..=500).contains(&questions.len()) {
        return Err(AppError::Validation(
            "Nhập tiêu đề tối đa 200 ký tự và từ 1 đến 500 câu hỏi.".into(),
        ));
    }
    for (index, question) in questions.iter().enumerate() {
        if !(1..=20_000).contains(&question.content.trim().chars().count())
            || question.options.len() > 20
            || question.score < Decimal::new(1, 2)
            || question.score > Decimal::from(100)
            || question.score.normalize().scale() > 2
            || question
                .options
                .iter()
                .any(|option| !(1..=10_000).contains(&option.content.trim().chars().count()))
        {
            return Err(AppError::Validation(format!(
                "Nội dung, lựa chọn hoặc số điểm câu {} không hợp lệ.",
                index + 1
            )));
        }
    }
    Ok(())
}

/// EC-QUIZ-IMPORT-001: Atomic commit rejects any unverified answers; idempotent retry returns existing result.
pub async fn commit_exam_import(
    State(state): State<AppState>,
    auth: AuthContext,
    Path(public_id): Path<String>,
    Query(query): Query<DraftRevision>,
) -> AppResult<Json<ApiResponse<Value>>> {
    auth.require_role("teacher")?;
    if !is_valid_public_id(&public_id) {
        return Err(AppError::NotFound(
            "Không tìm thấy bản nhập đề.".to_string(),
        ));
    }

    let mut tx = state.db.begin().await?;

    #[derive(FromRow)]
    struct ImportRow {
        id: u64,
        workspace_id: u64,
        revision: u32,
        status: String,
        draft: sqlx::types::Json<Value>,
        result: Option<sqlx::types::Json<Value>>,
    }

    let imp = sqlx::query_as::<_, ImportRow>(
        "SELECT id, workspace_id, revision, status, draft, result
         FROM exam_imports
         WHERE public_id = ? AND owner_teacher_id = ? AND workspace_id = ? FOR UPDATE",
    )
    .bind(&public_id)
    .bind(auth.user_id)
    .bind(auth.active_workspace_id)
    .fetch_optional(&mut *tx)
    .await?
    .ok_or_else(|| AppError::NotFound("Không tìm thấy bản nhập đề.".to_string()))?;

    // Idempotent retry returns existing committed result
    if imp.status.eq_ignore_ascii_case("COMMITTED") {
        tx.commit().await?;
        return Ok(Json(ApiResponse::ok(
            imp.result
                .map(|j| j.0)
                .unwrap_or_else(|| json!({ "status": "COMMITTED" })),
        )));
    }
    if imp.status != "DRAFT" || query.revision.is_some_and(|rev| rev != imp.revision) {
        return Err(AppError::Conflict(
            "Bản nháp đã thay đổi hoặc đã xóa. Vui lòng tải lại.".into(),
        ));
    }

    let quiz_title = imp
        .draft
        .0
        .get("quiz_title")
        .and_then(Value::as_str)
        .unwrap_or("Đề kiểm tra nhập mới")
        .to_string();
    let questions: Vec<StagedImportQuestion> = serde_json::from_value(
        imp.draft
            .0
            .get("questions")
            .cloned()
            .unwrap_or(Value::Array(Vec::new())),
    )
    .map_err(|_| AppError::Validation("Dữ liệu bản nháp không hợp lệ.".to_string()))?;

    validate_draft(&quiz_title, &questions)?;

    // EC-QUIZ-IMPORT-001: Block commit if ANY question lacks teacher answer confirmation
    for (idx, q) in questions.iter().enumerate() {
        let correct = q.options.iter().filter(|option| option.is_correct).count();
        let valid_answers = match q.question_type.to_ascii_uppercase().as_str() {
            "SINGLE_CHOICE" => q.options.len() >= 2 && correct == 1,
            "TRUE_FALSE" => q.options.len() == 2 && correct == 1,
            "MULTIPLE_CHOICE" => q.options.len() >= 2 && correct > 0,
            "FILL_BLANK" => !q.options.is_empty() && correct == q.options.len(),
            "SHORT_ANSWER" | "ESSAY" => q.options.is_empty(),
            _ => false,
        };
        if !q.answer_verified || !valid_answers {
            return Err(AppError::Validation(format!(
                "Câu {} chưa được giáo viên xác nhận đáp án đúng (EC-QUIZ-IMPORT-001).",
                idx + 1
            )));
        }
    }

    let total_score: Decimal = questions.iter().map(|q| q.score).sum();
    if total_score > Decimal::new(99_999, 2) {
        return Err(AppError::Validation(
            "Tổng điểm đề thi tối đa 999,99.".into(),
        ));
    }
    let quiz_pub = new_public_id();
    let quiz_res = sqlx::query(
        "INSERT INTO quizzes (public_id, owner_teacher_id, workspace_id, title, default_duration, total_score, status, creation_mode, created_at, updated_at)
         VALUES (?, ?, ?, ?, 45, ?, 'PUBLISHED', 'STANDARD', NOW(), NOW())",
    )
    .bind(&quiz_pub)
    .bind(auth.user_id)
    .bind(imp.workspace_id)
    .bind(&quiz_title)
    .bind(total_score)
    .execute(&mut *tx)
    .await?;
    let quiz_id = quiz_res.last_insert_id();

    for (idx, q) in questions.iter().enumerate() {
        let q_pub = new_public_id();
        let q_res = sqlx::query(
            "INSERT INTO questions (public_id, owner_teacher_id, workspace_id, type, content, default_score, difficulty, created_at, updated_at)
             VALUES (?, ?, ?, ?, ?, ?, 'MEDIUM', NOW(), NOW())",
        )
        .bind(&q_pub)
        .bind(auth.user_id)
        .bind(imp.workspace_id)
        .bind(q.question_type.to_ascii_uppercase())
        .bind(q.content.trim())
        .bind(q.score)
        .execute(&mut *tx)
        .await?;
        let q_id = q_res.last_insert_id();

        for (opt_idx, opt) in q.options.iter().enumerate() {
            sqlx::query(
                "INSERT INTO question_options (question_id, content, is_correct, sort_order, created_at, updated_at)
                 VALUES (?, ?, ?, ?, NOW(), NOW())",
            )
            .bind(q_id)
            .bind(opt.content.trim())
            .bind(i8::from(opt.is_correct))
            .bind((opt_idx + 1) as u32)
            .execute(&mut *tx)
            .await?;
        }

        sqlx::query(
            "INSERT INTO quiz_questions (quiz_id, question_id, score, sort_order, created_at, updated_at)
             VALUES (?, ?, ?, ?, NOW(), NOW())",
        )
        .bind(quiz_id)
        .bind(q_id)
        .bind(q.score)
        .bind((idx + 1) as u32)
        .execute(&mut *tx)
        .await?;
    }

    let result_json = json!({
        "quiz_public_id": quiz_pub,
        "questions_imported": questions.len(),
        "total_score": total_score.to_string()
    });

    sqlx::query(
        "UPDATE exam_imports SET status = 'COMMITTED', quiz_id = ?, result = ?, updated_at = NOW() WHERE id = ?",
    )
    .bind(quiz_id)
    .bind(sqlx::types::Json(&result_json))
    .bind(imp.id)
    .execute(&mut *tx)
    .await?;

    tx.commit().await?;
    Ok(Json(ApiResponse::ok(result_json)))
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;

    #[test]
    fn cloze_token_extraction_and_duplicate_guard() {
        assert_eq!(
            extract_cloze_tokens("The [[1]] jumped over the [[2]] fox."),
            Ok(vec![1, 2])
        );
        assert_eq!(
            extract_cloze_tokens("Duplicate [[1]] and [[1]]."),
            Err("DUPLICATE_CLOZE_TOKEN")
        );
    }
}

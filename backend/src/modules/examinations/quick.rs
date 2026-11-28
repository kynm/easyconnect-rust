use super::{QuizQRow, question_blocks};
use crate::app::AppState;
use crate::error::{AppError, AppResult};
use crate::modules::auth::AuthContext;
use crate::security::audit::record_audit;
use crate::shared::{ApiResponse, is_valid_public_id, new_public_id};
use axum::extract::{Path, State};
use axum::http::header::CACHE_CONTROL;
use axum::response::IntoResponse;
use axum::routing::{get, post};
use axum::{Json, Router};
use chrono::{DateTime, Timelike, Utc};
use rand::seq::SliceRandom;
use rust_decimal::{Decimal, RoundingStrategy};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sqlx::{FromRow, MySqlConnection};
use std::collections::HashSet;

const MAX_QUESTIONS: usize = 500;

pub(super) fn router() -> Router<AppState> {
    Router::new()
        .route(
            "/api/v1/classes/{class}/quick-quizzes/banks",
            get(list_banks),
        )
        .route(
            "/api/v1/classes/{class}/quick-quizzes/preview",
            post(preview),
        )
        .route("/api/v1/classes/{class}/quick-quizzes", post(create))
}

async fn class_scope(
    conn: &mut MySqlConnection,
    auth: &AuthContext,
    class: &str,
    lock: bool,
) -> AppResult<(u64, Option<u64>)> {
    auth.require_role("teacher")?;
    if !is_valid_public_id(class) {
        return Err(AppError::NotFound("Không tìm thấy lớp học.".into()));
    }
    let query = format!(
        "SELECT c.id, c.workspace_id FROM classes c
         WHERE c.public_id = ? AND c.status = 'ACTIVE' AND (c.workspace_id IS NULL OR c.workspace_id = ?)
           AND (c.owner_teacher_id = ? OR EXISTS (SELECT 1 FROM class_members cm
                WHERE cm.class_id = c.id AND cm.user_id = ? AND cm.status = 'ACTIVE'
                AND cm.role IN ('OWNER','TEACHER','ASSISTANT'))){}",
        if lock { " FOR UPDATE" } else { "" }
    );
    sqlx::query_as(&query)
        .bind(class)
        .bind(auth.active_workspace_id)
        .bind(auth.user_id)
        .bind(auth.user_id)
        .fetch_optional(conn)
        .await?
        .ok_or_else(|| {
            AppError::Forbidden("Bạn không có quyền giao bài kiểm tra cho lớp này.".into())
        })
}

#[derive(FromRow, Serialize)]
struct BankOption {
    public_id: String,
    name: String,
    available: i64,
}

async fn list_banks(
    State(state): State<AppState>,
    auth: AuthContext,
    Path(class): Path<String>,
) -> AppResult<impl IntoResponse> {
    let mut conn = state.db.acquire().await?;
    let _ = class_scope(&mut conn, &auth, &class, false).await?;
    let banks = sqlx::query_as::<_, BankOption>(
        "SELECT b.public_id, b.name, (SELECT COUNT(*) FROM questions q WHERE q.question_bank_id = b.id
                  AND q.owner_teacher_id = b.owner_teacher_id AND (q.workspace_id IS NULL OR q.workspace_id = ?)) AS available
         FROM question_banks b WHERE b.owner_teacher_id = ? AND (b.workspace_id IS NULL OR b.workspace_id = ?)
         ORDER BY b.id",
    ).bind(auth.active_workspace_id).bind(auth.user_id).bind(auth.active_workspace_id).fetch_all(&mut *conn).await?;
    Ok((
        [(CACHE_CONTROL, "private, no-store")],
        Json(ApiResponse::ok(banks)),
    ))
}

#[derive(Deserialize)]
struct BankRule {
    bank_public_id: String,
    count: usize,
}

#[derive(Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
enum Retake {
    NewQuestions,
    KeepQuestions,
}

#[derive(Deserialize)]
struct Request {
    title: String,
    rules: Vec<BankRule>,
    open_at: DateTime<Utc>,
    close_at: Option<DateTime<Utc>>,
    duration_minutes: u32,
    attempt_limit: u16,
    shuffle_questions: bool,
    shuffle_options: bool,
    retake_mode: Retake,
}

impl Request {
    fn validate(&mut self) -> AppResult<()> {
        self.open_at = self.open_at.with_nanosecond(0).unwrap_or(self.open_at);
        self.close_at = self
            .close_at
            .map(|date| date.with_nanosecond(0).unwrap_or(date));
        let mut ids = HashSet::new();
        let sum = self
            .rules
            .iter()
            .fold(0_usize, |total, rule| total.saturating_add(rule.count));
        let supported_date =
            |date: DateTime<Utc>| (1..=i64::from(i32::MAX)).contains(&date.timestamp());
        if !(3..=200).contains(&self.title.trim().chars().count())
            || !(1..=300).contains(&self.duration_minutes)
            || !(1..=99).contains(&self.attempt_limit)
            || !supported_date(self.open_at)
            || self
                .close_at
                .is_some_and(|date| !supported_date(date) || date <= self.open_at)
            || !(1..=MAX_QUESTIONS).contains(&sum)
            || self.rules.len() > 50
            || self.rules.iter().any(|rule| {
                !is_valid_public_id(&rule.bank_public_id) || !ids.insert(&rule.bank_public_id)
            })
        {
            return Err(AppError::Validation(
                "Kiểm tra tiêu đề, số câu hỏi, thời gian và ngân hàng đã chọn.".into(),
            ));
        }
        Ok(())
    }
}

async fn pool(
    conn: &mut MySqlConnection,
    bank: u64,
    owner: u64,
    workspace: Option<u64>,
) -> AppResult<Vec<QuizQRow>> {
    Ok(sqlx::query_as::<_, QuizQRow>(
        "SELECT q.id AS question_id, q.default_score AS score, q.type AS q_type, q.content, q.media,
                q.question_group_id AS group_id, q.group_order, q.blank_number
         FROM questions q JOIN question_banks b ON b.id = q.question_bank_id AND b.owner_teacher_id = q.owner_teacher_id
         WHERE b.id = ? AND b.owner_teacher_id = ? AND (b.workspace_id IS NULL OR b.workspace_id = ?)
           AND (q.workspace_id IS NULL OR q.workspace_id = ?) ORDER BY q.id",
    ).bind(bank).bind(owner).bind(workspace).bind(workspace).fetch_all(conn).await?)
}

fn select_questions(questions: Vec<QuizQRow>, count: usize) -> AppResult<Vec<QuizQRow>> {
    let mut blocks = question_blocks(questions);
    blocks.shuffle(&mut rand::thread_rng());
    let mut choices = vec![None; count + 1];
    if let Some(first) = choices.first_mut() {
        *first = Some((0, 0));
    }
    for (index, block) in blocks.iter().enumerate() {
        let size = block.len();
        for total in (size..=count).rev() {
            if choices[total].is_none() && choices[total - size].is_some() {
                choices[total] = Some((total - size, index));
            }
        }
        if choices[count].is_some() {
            break;
        }
    }
    let mut selected = HashSet::new();
    let mut remaining = count;
    while remaining > 0 {
        let (previous, index) = choices[remaining].ok_or_else(|| {
            AppError::Validation(
                "Không thể chọn đúng số câu mà vẫn giữ nguyên nhóm. Vui lòng điều chỉnh số câu."
                    .into(),
            )
        })?;
        selected.insert(index);
        remaining = previous;
    }
    Ok(blocks
        .into_iter()
        .enumerate()
        .filter(|(index, _)| selected.contains(index))
        .flat_map(|(_, block)| block)
        .collect())
}

fn rule_integer(value: &Value) -> Option<u64> {
    value.as_u64().or_else(|| value.as_str()?.parse().ok())
}

pub(crate) async fn ensure_question_removable(
    conn: &mut MySqlConnection,
    bank: u64,
    question: u64,
    owner: u64,
) -> AppResult<()> {
    let assigned: Vec<(sqlx::types::Json<Value>, Option<u64>)> = sqlx::query_as(
        "SELECT a.question_source_rules, q.workspace_id FROM quiz_assignments a JOIN quizzes q ON q.id = a.quiz_id
         WHERE a.creation_mode = 'QUICK' AND q.owner_teacher_id = ?
           AND (JSON_CONTAINS(a.question_source_rules, JSON_OBJECT('bank_id', ?))
             OR JSON_CONTAINS(a.question_source_rules, JSON_OBJECT('bank_id', CAST(? AS CHAR)))) FOR UPDATE",
    ).bind(owner).bind(bank).bind(bank).fetch_all(&mut *conn).await?;
    let conflict = || {
        AppError::Conflict("Xóa câu hỏi này sẽ ảnh hưởng đến bài kiểm tra nhanh đã giao.".into())
    };
    if assigned.is_empty() {
        return Ok(());
    }
    let used: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM attempt_questions aq JOIN quiz_attempts att ON att.id = aq.quiz_attempt_id
         JOIN quiz_assignments qa ON qa.id = att.quiz_assignment_id
         WHERE aq.original_question_id = ? AND qa.creation_mode = 'QUICK' AND qa.retake_mode = 'KEEP_QUESTIONS'",
    ).bind(question).fetch_one(&mut *conn).await?;
    if used > 0 {
        return Err(conflict());
    }
    for (rules, workspace) in assigned {
        if let Some(rules) = rules.0.as_array() {
            for rule in rules
                .iter()
                .filter(|rule| rule_integer(&rule["bank_id"]) == Some(bank))
            {
                let size = rule_integer(&rule["count"])
                    .and_then(|value| usize::try_from(value).ok())
                    .filter(|size| *size <= MAX_QUESTIONS)
                    .ok_or_else(conflict)?;
                let mut questions = pool(conn, bank, owner, workspace).await?;
                questions.retain(|item| item.question_id != question);
                select_questions(questions, size).map_err(|_| conflict())?;
            }
        }
    }
    Ok(())
}

struct Selection {
    bank: u64,
    name: String,
    available: usize,
    selected: Vec<QuizQRow>,
}

async fn select_rules(
    conn: &mut MySqlConnection,
    auth: &AuthContext,
    rules: &[BankRule],
    lock: bool,
) -> AppResult<Vec<Selection>> {
    let mut ordered: Vec<_> = rules
        .iter()
        .enumerate()
        .filter(|(_, rule)| rule.count > 0)
        .collect();
    ordered.sort_by_key(|(_, rule)| &rule.bank_public_id);
    let mut selections = Vec::new();
    for (index, rule) in ordered {
        let query = format!(
            "SELECT id, name FROM question_banks WHERE public_id = ? AND owner_teacher_id = ?
             AND (workspace_id IS NULL OR workspace_id = ?){}",
            if lock { " FOR UPDATE" } else { "" }
        );
        let (id, name): (u64, String) = sqlx::query_as(&query)
            .bind(&rule.bank_public_id)
            .bind(auth.user_id)
            .bind(auth.active_workspace_id)
            .fetch_optional(&mut *conn)
            .await?
            .ok_or_else(|| {
                AppError::NotFound("Không tìm thấy ngân hàng câu hỏi của bạn.".into())
            })?;
        let questions = pool(conn, id, auth.user_id, auth.active_workspace_id).await?;
        let available = questions.len();
        if rule.count > available {
            return Err(AppError::Validation(format!(
                "Bộ câu hỏi {name} chỉ có {available} câu phù hợp."
            )));
        }
        let selected = select_questions(questions, rule.count)?;
        selections.push((
            index,
            Selection {
                bank: id,
                name,
                available,
                selected,
            },
        ));
    }
    selections.sort_by_key(|(index, _)| *index);
    Ok(selections
        .into_iter()
        .map(|(_, selection)| selection)
        .collect())
}

#[derive(Serialize, FromRow)]
struct PreviewOption {
    content: String,
    is_correct: bool,
}

#[derive(Serialize)]
struct PreviewQuestion {
    bank_name: String,
    content: String,
    question_type: String,
    group: Option<(String, String)>,
    options: Vec<PreviewOption>,
}

async fn preview(
    State(state): State<AppState>,
    auth: AuthContext,
    Path(class): Path<String>,
    Json(mut request): Json<Request>,
) -> AppResult<impl IntoResponse> {
    let mut conn = state.db.acquire().await?;
    let _ = class_scope(&mut conn, &auth, &class, false).await?;
    request.validate()?;
    let selections = select_rules(&mut conn, &auth, &request.rules, false).await?;
    let mut result = Vec::new();
    for bank in selections {
        for question in bank.selected {
            let group = if let Some(id) = question.group_id {
                sqlx::query_as("SELECT title, content FROM question_groups WHERE id = ? AND owner_teacher_id = ?")
                    .bind(id).bind(auth.user_id).fetch_optional(&mut *conn).await?
            } else {
                None
            };
            let options = sqlx::query_as::<_, PreviewOption>(
                "SELECT content, (is_correct <> 0) AS is_correct FROM question_options WHERE question_id = ? ORDER BY sort_order, id",
            ).bind(question.question_id).fetch_all(&mut *conn).await?;
            result.push(PreviewQuestion {
                bank_name: bank.name.clone(),
                content: question.content,
                question_type: question.q_type,
                group,
                options,
            });
        }
    }
    Ok((
        [(CACHE_CONTROL, "private, no-store")],
        Json(ApiResponse::ok(result)),
    ))
}

async fn create(
    State(state): State<AppState>,
    auth: AuthContext,
    Path(class): Path<String>,
    Json(mut request): Json<Request>,
) -> AppResult<Json<ApiResponse<Value>>> {
    let mut tx = state.db.begin().await?;
    let (class_id, workspace) = class_scope(&mut tx, &auth, &class, true).await?;
    request.validate()?;
    let selections = select_rules(&mut tx, &auth, &request.rules, true).await?;
    let count: usize = selections.iter().map(|bank| bank.selected.len()).sum();
    let stored_rules: Vec<_> = selections.iter().map(|bank| json!({
        "bank_id":bank.bank, "bank_name":bank.name, "available":bank.available, "count":bank.selected.len()
    })).collect();
    let quiz_public_id = new_public_id();
    let quiz_id = sqlx::query(
        "INSERT INTO quizzes (public_id, owner_teacher_id, workspace_id, title, description, default_duration,
                             total_score, status, creation_mode, created_at, updated_at)
         VALUES (?, ?, ?, ?, ?, ?, 10, 'READY', 'QUICK', NOW(), NOW())",
    ).bind(&quiz_public_id).bind(auth.user_id).bind(workspace.or(auth.active_workspace_id)).bind(request.title.trim())
     .bind(format!("Kiểm tra nhanh gồm {count} câu hỏi từ ngân hàng câu hỏi.")).bind(request.duration_minutes)
     .execute(&mut *tx).await?.last_insert_id();
    let public_id = new_public_id();
    let retake = match request.retake_mode {
        Retake::NewQuestions => "NEW_QUESTIONS",
        Retake::KeepQuestions => "KEEP_QUESTIONS",
    };
    let assignment = sqlx::query(
        "INSERT INTO quiz_assignments (public_id, quiz_id, class_id, open_at, close_at, duration_minutes, attempt_limit,
          shuffle_questions, shuffle_options, show_score_policy, show_answer_policy, status, creation_mode,
          question_source_rules, retake_mode, created_at, updated_at)
         VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, 'AFTER_CLOSE', 'AFTER_CLOSE', 'ACTIVE', 'QUICK', ?, ?, NOW(), NOW())",
    ).bind(&public_id).bind(quiz_id).bind(class_id).bind(request.open_at).bind(request.close_at).bind(request.duration_minutes)
     .bind(request.attempt_limit).bind(request.shuffle_questions).bind(request.shuffle_options)
     .bind(sqlx::types::Json(stored_rules)).bind(retake).execute(&mut *tx).await?.last_insert_id();
    tx.commit().await?;
    record_audit(
        &state.db,
        Some(auth.user_id),
        "QUICK_QUIZ_CREATE",
        Some("QuizAssignment"),
        Some(assignment),
        json!({"class_public_id":class, "quiz_public_id":quiz_public_id, "total_questions":count}),
        None,
        None,
    )
    .await;
    Ok(Json(ApiResponse::ok(
        json!({"assignment_public_id":public_id, "quiz_public_id":quiz_public_id}),
    )))
}

pub(super) struct AttemptRules<'a> {
    pub(super) assignment: u64,
    pub(super) student: u64,
    pub(super) attempt: u64,
    pub(super) owner: u64,
    pub(super) workspace: Option<u64>,
    pub(super) score: Decimal,
    pub(super) keep_questions: bool,
    pub(super) rules: Option<&'a Value>,
}

pub(super) async fn attempt_questions(
    conn: &mut MySqlConnection,
    context: AttemptRules<'_>,
) -> AppResult<Vec<QuizQRow>> {
    let unavailable =
        || AppError::Conflict("Bộ câu hỏi của bài kiểm tra không còn khả dụng.".into());
    let mut questions = if context.keep_questions {
        sqlx::query_as::<_, QuizQRow>(
            "SELECT q.id AS question_id, q.default_score AS score, q.type AS q_type, q.content, q.media,
                    q.question_group_id AS group_id, q.group_order, q.blank_number
             FROM attempt_questions a JOIN questions q ON q.id = a.original_question_id
             WHERE a.quiz_attempt_id = (
                SELECT id FROM quiz_attempts WHERE quiz_assignment_id = ? AND student_id = ? AND id <> ?
                ORDER BY id DESC LIMIT 1)
               AND q.owner_teacher_id = ? AND (q.workspace_id IS NULL OR q.workspace_id = ?)
             ORDER BY a.display_order, a.id",
        ).bind(context.assignment).bind(context.student).bind(context.attempt).bind(context.owner)
         .bind(context.workspace).fetch_all(&mut *conn).await?
    } else {
        Vec::new()
    };
    let rules = context
        .rules
        .and_then(Value::as_array)
        .ok_or_else(unavailable)?;
    let mut quantity = 0_usize;
    let mut banks = HashSet::new();
    let reuse = !questions.is_empty();
    for rule in rules {
        let Some(count) = rule_integer(&rule["count"]).filter(|count| *count > 0) else {
            continue;
        };
        let count = usize::try_from(count).map_err(|_| unavailable())?;
        let bank = rule_integer(&rule["bank_id"])
            .filter(|id| banks.insert(*id))
            .ok_or_else(unavailable)?;
        quantity = quantity
            .checked_add(count)
            .filter(|total| *total <= MAX_QUESTIONS)
            .ok_or_else(unavailable)?;
        if !reuse {
            let bank_questions = pool(conn, bank, context.owner, context.workspace).await?;
            let mut selected =
                select_questions(bank_questions, count).map_err(|_| unavailable())?;
            questions.append(&mut selected);
        }
    }
    if questions.is_empty() || questions.len() != quantity {
        return Err(unavailable());
    }
    let score = (context.score / Decimal::from(questions.len()))
        .round_dp_with_strategy(2, RoundingStrategy::MidpointAwayFromZero);
    for question in &mut questions {
        question.score = score;
    }
    Ok(questions)
}

use super::{PageQuery, require_class_staff};
use crate::app::AppState;
use crate::error::{AppError, AppResult};
use crate::modules::auth::AuthContext;
use crate::shared::{ApiResponse, PaginationMeta, is_valid_public_id};
use axum::Json;
use axum::extract::{Path, Query, State};
use axum::http::header::CACHE_CONTROL;
use axum::response::IntoResponse;
use rust_decimal::{Decimal, RoundingStrategy};
use serde::Serialize;
use sqlx::{FromRow, MySql, QueryBuilder};
use std::collections::HashMap;

#[derive(Serialize, FromRow)]
struct Header {
    public_id: String,
    title: String,
    kind: String,
    max_score: Decimal,
}

#[derive(FromRow)]
struct Student {
    id: u64,
    public_id: String,
    name: String,
    email: Option<String>,
    avatar_url: Option<String>,
}

#[derive(FromRow)]
struct ResultRow {
    student_id: u64,
    assessment_public_id: String,
    kind: String,
    score: Option<Decimal>,
    status: String,
}

#[derive(Serialize)]
struct Cell {
    score: Option<Decimal>,
    status: String,
}

#[derive(Serialize)]
struct Row {
    student_public_id: String,
    student_name: String,
    student_email: Option<String>,
    student_avatar_url: Option<String>,
    cells: Vec<Cell>,
    overall_average: Decimal,
}

#[derive(Serialize)]
struct Gradebook {
    headers: Vec<Header>,
    rows: Vec<Row>,
    pagination: PaginationMeta,
}

pub(super) async fn details(
    State(state): State<AppState>,
    auth: AuthContext,
    Path(class): Path<String>,
    Query(page): Query<PageQuery>,
) -> AppResult<impl IntoResponse> {
    auth.require_role("teacher")?;
    if !is_valid_public_id(&class) {
        return Err(AppError::NotFound("Không tìm thấy lớp học.".into()));
    }
    let class_id = require_class_staff(&state, &auth, &class).await?;
    let mut tx = state.db.begin().await?;
    let total: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM class_members WHERE class_id = ? AND role = 'STUDENT' AND status = 'ACTIVE'",
    )
    .bind(class_id).fetch_one(&mut *tx).await?;
    let total = total as u64;
    let per_page = page.per_page.unwrap_or(25).clamp(1, 100);
    let last_page = total.div_ceil(per_page).max(1);
    let current_page = page.page.unwrap_or(1).clamp(1, last_page);
    let students = sqlx::query_as::<_, Student>(
        "SELECT u.id, u.public_id, u.name, u.email, u.avatar_url FROM class_members cm JOIN users u ON u.id = cm.user_id
         WHERE cm.class_id = ? AND cm.role = 'STUDENT' AND cm.status = 'ACTIVE'
         ORDER BY u.name, u.id LIMIT ? OFFSET ?",
    )
    .bind(class_id)
    .bind(per_page)
    .bind((current_page - 1) * per_page)
    .fetch_all(&mut *tx)
    .await?;
    let headers = sqlx::query_as::<_, Header>(
        "SELECT ap.public_id, a.title, CASE WHEN a.type = 'ESSAY' THEN 'ESSAY' ELSE 'HOMEWORK' END AS kind,
                a.max_score, 0 AS section, ap.id AS position
         FROM assignment_publications ap JOIN assignments a ON a.id = ap.assignment_id
         WHERE ap.class_id = ?
         UNION ALL
         SELECT qa.public_id, q.title, 'QUIZ' AS kind, q.total_score, 1 AS section, qa.id AS position
         FROM quiz_assignments qa JOIN quizzes q ON q.id = qa.quiz_id
         WHERE qa.class_id = ?
         ORDER BY section, position",
    ).bind(class_id).bind(class_id).fetch_all(&mut *tx).await?;

    let mut results = HashMap::new();
    if !students.is_empty() && !headers.is_empty() {
        let mut query = QueryBuilder::<MySql>::new(
            "WITH ranked AS (
               SELECT qa.student_id, qas.public_id AS assessment_public_id, 'QUIZ' AS kind,
                      qa.final_score AS score, qa.status,
                      ROW_NUMBER() OVER(PARTITION BY qa.quiz_assignment_id, qa.student_id
                                        ORDER BY qa.final_score DESC, qa.id ASC) AS best
               FROM quiz_attempts qa JOIN quiz_assignments qas ON qas.id = qa.quiz_assignment_id
               WHERE qa.status IN ('SUBMITTED', 'TIMED_OUT', 'GRADED') AND qas.class_id = ",
        );
        query.push_bind(class_id).push(" AND qa.student_id IN (");
        {
            let mut ids = query.separated(", ");
            for student in &students {
                ids.push_bind(student.id);
            }
        }
        query.push(
            ")) SELECT student_id, assessment_public_id, kind, score, status FROM ranked WHERE best = 1
             UNION ALL SELECT s.student_id, ap.public_id,
                    CASE WHEN a.type = 'ESSAY' THEN 'ESSAY' ELSE 'HOMEWORK' END AS kind, s.score, s.status
             FROM submissions s JOIN assignment_publications ap ON ap.id = s.assignment_publication_id
             JOIN assignments a ON a.id = ap.assignment_id
             WHERE s.deleted_at IS NULL AND ap.class_id = ",
        );
        query.push_bind(class_id).push(" AND s.student_id IN (");
        {
            let mut ids = query.separated(", ");
            for student in &students {
                ids.push_bind(student.id);
            }
        }
        query.push(")");
        for result in query
            .build_query_as::<ResultRow>()
            .fetch_all(&mut *tx)
            .await?
        {
            results.insert(
                (result.student_id, result.kind, result.assessment_public_id),
                Cell {
                    score: result.score,
                    status: result.status,
                },
            );
        }
    }
    tx.commit().await?;
    let rows = students
        .into_iter()
        .map(|student| {
            let mut earned = Decimal::ZERO;
            let mut possible = Decimal::ZERO;
            let cells = headers
                .iter()
                .map(|header| {
                    let cell = results
                        .remove(&(student.id, header.kind.clone(), header.public_id.clone()))
                        .unwrap_or_else(|| Cell {
                            score: None,
                            status: if header.kind == "QUIZ" {
                                "NOT_ATTEMPTED"
                            } else {
                                "NOT_SUBMITTED"
                            }
                            .into(),
                        });
                    if let Some(score) = cell.score {
                        earned += score;
                        possible += header.max_score;
                    }
                    cell
                })
                .collect();
            let overall_average = if possible > Decimal::ZERO {
                (earned * Decimal::TEN / possible)
                    .round_dp_with_strategy(2, RoundingStrategy::MidpointAwayFromZero)
            } else {
                Decimal::ZERO
            };
            Row {
                student_public_id: student.public_id,
                student_name: student.name,
                student_email: student.email,
                student_avatar_url: student.avatar_url,
                cells,
                overall_average,
            }
        })
        .collect();
    Ok((
        [(CACHE_CONTROL, "private, no-store")],
        Json(ApiResponse::ok(Gradebook {
            headers,
            rows,
            pagination: PaginationMeta {
                current_page,
                per_page,
                total,
                last_page,
            },
        })),
    ))
}

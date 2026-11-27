use crate::error::{AppError, AppResult};
use crate::shared::new_public_id;
use chrono::{DateTime, Utc};
use rust_decimal::Decimal;
use sqlx::{FromRow, MySqlConnection};

#[derive(FromRow)]
pub(super) struct Publication {
    pub id: u64,
    class_id: u64,
    open_at: Option<DateTime<Utc>>,
    due_at: Option<DateTime<Utc>>,
    allow_late: bool,
    allow_resubmit: bool,
    scope: Option<String>,
    status: String,
    pub assignment_type: String,
    submission_type: String,
}

impl Publication {
    pub fn accepts_text(&self) -> bool {
        self.assignment_type == "HOMEWORK"
            && matches!(
                self.submission_type.as_str(),
                "ALL" | "BOTH" | "TEXT" | "ONLINE_TEXT"
            )
    }

    pub fn accepts_files(&self) -> bool {
        self.assignment_type == "ESSAY"
            || matches!(
                self.submission_type.as_str(),
                "ALL" | "BOTH" | "FILE" | "FILE_UPLOAD"
            )
    }

    pub fn status_when_submitted(&self, received_at: DateTime<Utc>) -> AppResult<&'static str> {
        if self.open_at.is_some_and(|opens| received_at < opens) {
            return Err(AppError::Forbidden("Bài tập chưa mở nộp.".into()));
        }
        if self.due_at.is_some_and(|due| received_at > due) {
            if !self.allow_late {
                return Err(AppError::Forbidden("Đã quá hạn nộp bài.".into()));
            }
            return Ok("LATE");
        }
        Ok("SUBMITTED")
    }

    pub fn require_resubmission_allowed(
        &self,
        previous: Option<&ExistingSubmission>,
    ) -> AppResult<()> {
        if let Some(previous) = previous {
            if previous.score.is_some()
                || previous.draft_score.is_some()
                || previous.status == "GRADED"
            {
                return Err(AppError::Forbidden(
                    "Bài làm đã được chấm điểm nên không thể nộp lại.".into(),
                ));
            }
            if previous.deleted_at.is_none() && !self.allow_resubmit {
                return Err(AppError::Forbidden(
                    "Bài tập này không cho phép nộp lại.".into(),
                ));
            }
        }
        Ok(())
    }
}

pub(super) async fn lock_publication(
    db: &mut MySqlConnection,
    public_id: &str,
    student_id: u64,
) -> AppResult<Publication> {
    let item = sqlx::query_as::<_, Publication>(
        "SELECT ap.id, ap.class_id, ap.open_at, ap.due_at, ap.allow_late, ap.allow_resubmit,
                ap.assignment_scope AS scope, ap.status, a.type AS assignment_type, a.submission_type
         FROM assignment_publications ap JOIN assignments a ON a.id = ap.assignment_id
         WHERE ap.public_id = ? FOR UPDATE OF ap",
    )
    .bind(public_id)
    .fetch_optional(&mut *db)
    .await?
    .ok_or_else(|| AppError::NotFound("Không tìm thấy bài tập được giao.".into()))?;
    if item.status != "PUBLISHED" {
        return Err(AppError::Forbidden("Bài tập hiện không mở nộp.".into()));
    }
    let member: Option<u64> = sqlx::query_scalar(
        "SELECT cm.id FROM class_members cm JOIN classes c ON c.id = cm.class_id
         WHERE cm.class_id = ? AND cm.user_id = ? AND cm.role = 'STUDENT'
           AND cm.status = 'ACTIVE' AND c.status = 'ACTIVE' LIMIT 1 FOR UPDATE OF cm",
    )
    .bind(item.class_id)
    .bind(student_id)
    .fetch_optional(&mut *db)
    .await?;
    if member.is_none() {
        return Err(AppError::Forbidden(
            "Bạn không thuộc lớp học đang hoạt động.".into(),
        ));
    }
    if item
        .scope
        .as_deref()
        .is_some_and(|scope| !scope.eq_ignore_ascii_case("all"))
    {
        let assigned: bool = sqlx::query_scalar(
            "SELECT EXISTS(SELECT 1 FROM assignment_publication_students
             WHERE assignment_publication_id = ? AND student_id = ?)",
        )
        .bind(item.id)
        .bind(student_id)
        .fetch_one(&mut *db)
        .await?;
        if !assigned {
            return Err(AppError::NotFound(
                "Không tìm thấy bài tập được giao.".into(),
            ));
        }
    }
    Ok(item)
}

#[derive(FromRow)]
pub(super) struct ExistingSubmission {
    pub id: u64,
    pub public_id: String,
    pub status: String,
    pub score: Option<Decimal>,
    pub draft_score: Option<Decimal>,
    pub deleted_at: Option<DateTime<Utc>>,
    pub submitted_at: Option<DateTime<Utc>>,
    pub content: Option<String>,
}

pub(super) async fn lock_existing(
    db: &mut MySqlConnection,
    publication_id: u64,
    student_id: u64,
) -> AppResult<Option<ExistingSubmission>> {
    Ok(sqlx::query_as(
        "SELECT id, public_id, status, score, draft_score, deleted_at, submitted_at, content
         FROM submissions WHERE assignment_publication_id = ? AND student_id = ? FOR UPDATE",
    )
    .bind(publication_id)
    .bind(student_id)
    .fetch_optional(db)
    .await?)
}

pub(super) async fn save(
    db: &mut MySqlConnection,
    publication_id: u64,
    student_id: u64,
    previous: Option<&ExistingSubmission>,
    content: &str,
    status: &str,
    submitted_at: DateTime<Utc>,
) -> AppResult<(u64, String)> {
    if let Some(previous) = previous {
        if previous
            .submitted_at
            .is_some_and(|current| submitted_at < current)
        {
            return Err(AppError::Conflict(
                "Đã nhận bài nộp mới hơn. Vui lòng tải lại.".into(),
            ));
        }
        sqlx::query(
            "UPDATE submissions SET content = ?, status = ?, submitted_at = ?, deleted_at = NULL,
             updated_at = NOW() WHERE id = ?",
        )
        .bind(content)
        .bind(status)
        .bind(submitted_at)
        .bind(previous.id)
        .execute(db)
        .await?;
        return Ok((previous.id, previous.public_id.clone()));
    }

    let public_id = new_public_id();
    let result = sqlx::query(
        "INSERT INTO submissions (public_id, assignment_publication_id, student_id, content, status,
             submitted_at, created_at, updated_at) VALUES (?, ?, ?, ?, ?, ?, NOW(), NOW())",
    )
    .bind(&public_id)
    .bind(publication_id)
    .bind(student_id)
    .bind(content)
    .bind(status)
    .bind(submitted_at)
    .execute(db)
    .await?;
    Ok((result.last_insert_id(), public_id))
}

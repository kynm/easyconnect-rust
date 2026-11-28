use super::files::{self, IncomingFile, PendingFiles};
use super::publications::AssignmentFilter;
use crate::app::AppState;
use crate::error::{AppError, AppResult};
use crate::modules::auth::AuthContext;
use crate::security::audit::record_audit;
use crate::shared::{ApiResponse, is_valid_public_id, new_public_id};
use axum::extract::{DefaultBodyLimit, Multipart, Path, Query, State};
use axum::http::{HeaderMap, header::CACHE_CONTROL};
use axum::response::IntoResponse;
use axum::routing::{get, post};
use axum::{Json, Router};
use chrono::{DateTime, Utc};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize, de::DeserializeOwned};
use serde_json::{Value, json};
use sqlx::{FromRow, MySqlConnection, types::Json as DbJson};
use validator::Validate;

pub(super) fn router() -> Router<AppState> {
    let limit = DefaultBodyLimit::max(52 * 1024 * 1024);
    Router::new()
        .route(
            "/api/v1/essay-assessments",
            get(list).post(create).layer(limit),
        )
        .route(
            "/api/v1/essay-assessments/{public_id}",
            axum::routing::patch(update_draft).delete(delete_essay),
        )
        .route(
            "/api/v1/essay-assessments/{public_id}/status",
            post(transition),
        )
        .route(
            "/api/v1/essay-assessments/{public_id}/files/{index}",
            get(prompt_file),
        )
        .route(
            "/api/v1/assignment-publications/{public_id}/files/{index}",
            get(prompt_file),
        )
        .route(
            "/api/v1/essay-submissions/{public_id}/draft-grade",
            post(draft_grade).layer(limit),
        )
        .route(
            "/api/v1/essay-submissions/{public_id}/publish-grade",
            post(publish_grade),
        )
        .route(
            "/api/v1/essay-submissions/{public_id}/feedback/{index}",
            get(feedback_file),
        )
}

#[derive(Serialize, Deserialize)]
pub(super) struct Attachment {
    #[serde(default = "default_attachment_name")]
    name: String,
    path: Option<String>,
    size: Option<u64>,
    mime: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    teacher_file_public_id: Option<String>,
}

pub(super) async fn homework_files(
    conn: &mut MySqlConnection,
    auth: &AuthContext,
    ids: Vec<String>,
) -> AppResult<Vec<Attachment>> {
    let invalid = || AppError::Validation("Tệp đề bài phải thuộc kho học liệu của bạn.".into());
    if ids.len() > 50 || ids.iter().any(|id| !is_valid_public_id(id)) {
        return Err(invalid());
    }
    let mut files: Vec<Attachment> = Vec::with_capacity(ids.len());
    for id in ids {
        if files
            .iter()
            .any(|file| file.teacher_file_public_id.as_ref() == Some(&id))
        {
            continue;
        }
        let (name, mime, size): (String, String, u64) = sqlx::query_as(
            "SELECT original_name, mime_type, file_size FROM teacher_files
             WHERE public_id = ? AND teacher_id = ? AND (workspace_id IS NULL OR workspace_id = ?)
               AND deleted_at IS NULL AND UPPER(status) = 'READY' FOR SHARE",
        )
        .bind(&id)
        .bind(auth.user_id)
        .bind(auth.active_workspace_id)
        .fetch_optional(&mut *conn)
        .await?
        .ok_or_else(invalid)?;
        files.push(Attachment {
            name,
            path: None,
            size: Some(size),
            mime: Some(mime),
            teacher_file_public_id: Some(id),
        });
    }
    Ok(files)
}

fn default_attachment_name() -> String {
    "Tệp đính kèm".into()
}

#[derive(Serialize)]
pub(super) struct AttachmentLink {
    index: usize,
    name: String,
}

pub(super) fn links(metadata: Option<DbJson<Vec<Attachment>>>) -> Vec<AttachmentLink> {
    metadata
        .map(|files| {
            files
                .0
                .into_iter()
                .enumerate()
                .map(|(index, file)| AttachmentLink {
                    index,
                    name: file.name,
                })
                .collect()
        })
        .unwrap_or_default()
}

pub(super) fn serialize_links<S: serde::Serializer>(
    metadata: &Option<DbJson<Vec<Attachment>>>,
    serializer: S,
) -> Result<S::Ok, S::Error> {
    let links: Vec<_> = metadata
        .as_ref()
        .into_iter()
        .flat_map(|files| files.0.iter())
        .enumerate()
        .map(|(index, file)| AttachmentLink {
            index,
            name: file.name.clone(),
        })
        .collect();
    links.serialize(serializer)
}

async fn read_form<T: DeserializeOwned>(mut form: Multipart) -> AppResult<(T, Vec<IncomingFile>)> {
    let mut files = Vec::new();
    let mut data = None;
    while let Some(field) = form
        .next_field()
        .await
        .map_err(|_| AppError::Validation("Dữ liệu tự luận không hợp lệ.".into()))?
    {
        match field.name() {
            Some("data") if data.is_none() => {
                let value = field.text().await.map_err(|_| {
                    AppError::Validation("Không thể đọc thông tin bài tự luận.".into())
                })?;
                data = Some(serde_json::from_str(&value).map_err(|_| {
                    AppError::Validation("Thông tin bài tự luận không hợp lệ.".into())
                })?);
            }
            Some("file") if files.len() < 5 => files.push(files::read_file(field).await?),
            _ => {
                return Err(AppError::Validation(
                    "Trường tải lên không hợp lệ hoặc vượt quá 5 tệp.".into(),
                ));
            }
        }
    }
    let data = data.ok_or_else(|| AppError::Validation("Thiếu thông tin bài tự luận.".into()))?;
    files::check_essay_files(&files)?;
    Ok((data, files))
}

async fn store_attachments(
    db: &mut MySqlConnection,
    state: &AppState,
    actor_id: u64,
    owner: &str,
    pending: &mut PendingFiles,
    files: &[IncomingFile],
) -> AppResult<Vec<Attachment>> {
    if files.is_empty() {
        return Ok(Vec::new());
    }
    if state.config.google_drive_enabled
        && (state.config.is_production() || state.config.google_drive_required_local)
    {
        return Err(AppError::ServiceUnavailable(
            "Lưu tệp bài tự luận trên Google Drive chưa sẵn sàng.".into(),
        ));
    }
    let bytes: u64 = files.iter().map(|file| file.data.len() as u64).sum();
    let allowance: u64 = sqlx::query_scalar(
        "SELECT CAST(COALESCE(CASE WHEN NOT EXISTS (
                 SELECT 1 FROM easyconnect_subscriptions WHERE user_id = ? AND status = 'ACTIVE'
                       AND (expires_at IS NULL OR expires_at > NOW()))
             THEN (SELECT pe.feature_value FROM plan_entitlements pe JOIN plans p ON p.id = pe.plan_id
                   WHERE p.code = 'FREE' AND pe.feature_key = 'storage.max_bytes' LIMIT 1)
             END, '53687091200') AS UNSIGNED)",
    )
    .bind(actor_id).fetch_one(&mut *db).await?;
    sqlx::query(
        "INSERT INTO teacher_usages (user_id, active_classes_count, total_classes_count, storage_used_bytes, created_at, updated_at)
         VALUES (?, 0, 0, 0, NOW(), NOW()) ON DUPLICATE KEY UPDATE user_id = user_id",
    )
    .bind(actor_id).execute(&mut *db).await?;
    let charged = sqlx::query(
        "UPDATE teacher_usages SET storage_used_bytes = storage_used_bytes + ?, updated_at = NOW()
         WHERE user_id = ? AND storage_used_bytes + ? <= ?",
    )
    .bind(bytes)
    .bind(actor_id)
    .bind(bytes)
    .bind(allowance)
    .execute(&mut *db)
    .await?
    .rows_affected();
    if charged == 0 {
        return Err(AppError::Forbidden("Dung lượng lưu trữ không đủ.".into()));
    }
    let mut attachments = Vec::new();
    for file in files {
        let key = format!("assignments/{owner}/{}.{}", new_public_id(), file.extension);
        pending
            .write(&state.config.storage_dir, &key, &file.data)
            .await?;
        attachments.push(Attachment {
            name: file.name.clone(),
            path: Some(key),
            size: Some(file.data.len() as u64),
            mime: Some(file.mime.into()),
            teacher_file_public_id: None,
        });
    }
    Ok(attachments)
}

#[derive(Deserialize, Validate)]
struct DraftRequest {
    class_public_id: String,
    #[validate(length(min = 3, max = 200))]
    title: String,
    #[validate(length(max = 20000))]
    description: Option<String>,
    #[validate(length(max = 20000))]
    instructions: Option<String>,
    max_score: Decimal,
    open_at: DateTime<Utc>,
    due_at: DateTime<Utc>,
    allow_late: bool,
    allow_resubmit: bool,
}

async fn create(
    State(state): State<AppState>,
    auth: AuthContext,
    form: Multipart,
) -> AppResult<Json<ApiResponse<Value>>> {
    auth.require_role("teacher")?;
    let (mut draft, files) = read_form::<DraftRequest>(form).await?;
    draft.title = draft.title.trim().to_owned();
    draft
        .validate()
        .map_err(|error| AppError::Validation(error.to_string()))?;
    if !is_valid_public_id(&draft.class_public_id)
        || draft.open_at.timestamp() >= draft.due_at.timestamp()
        || draft.max_score < Decimal::new(1, 2)
        || draft.max_score > Decimal::from(100)
        || files.is_empty()
    {
        return Err(AppError::Validation(
            "Chọn lớp, tệp đề, điểm tối đa từ 0,01 đến 100 và hạn nộp sau giờ mở.".into(),
        ));
    }
    files::scan_files(&state, &files).await?;
    let mut tx = state.db.begin().await?;
    let (class_id, workspace_id): (u64, Option<u64>) = sqlx::query_as(
        "SELECT c.id, c.workspace_id FROM classes c WHERE c.public_id = ? AND c.status = 'ACTIVE'
         AND (c.workspace_id IS NULL OR c.workspace_id = ?)
         AND (c.owner_teacher_id = ? OR EXISTS (SELECT 1 FROM class_members cm WHERE cm.class_id = c.id
              AND cm.user_id = ? AND cm.status = 'ACTIVE' AND cm.role IN ('OWNER','TEACHER','ASSISTANT'))) FOR UPDATE",
    )
    .bind(&draft.class_public_id).bind(auth.active_workspace_id).bind(auth.user_id).bind(auth.user_id)
    .fetch_optional(&mut *tx).await?.ok_or_else(missing)?;
    let mut pending = PendingFiles::default();
    let attachments = store_attachments(
        &mut tx,
        &state,
        auth.user_id,
        &auth.public_id,
        &mut pending,
        &files,
    )
    .await?;
    let assignment_id = sqlx::query(
        "INSERT INTO assignments (public_id, owner_teacher_id, workspace_id, type, submission_type,
               title, description, instructions, max_score, attachments, created_at, updated_at)
         VALUES (?, ?, ?, 'ESSAY', 'FILE_UPLOAD', ?, ?, ?, ?, ?, NOW(), NOW())",
    )
    .bind(new_public_id())
    .bind(auth.user_id)
    .bind(workspace_id.or(auth.active_workspace_id))
    .bind(&draft.title)
    .bind(&draft.description)
    .bind(&draft.instructions)
    .bind(draft.max_score)
    .bind(DbJson(&attachments))
    .execute(&mut *tx)
    .await?
    .last_insert_id();
    let public_id = new_public_id();
    let id = sqlx::query(
        "INSERT INTO assignment_publications (public_id, assignment_id, class_id, open_at, due_at, allow_late,
               allow_resubmit, assignment_scope, status, created_at, updated_at)
         VALUES (?, ?, ?, ?, ?, ?, ?, 'all', 'DRAFT', NOW(), NOW())",
    )
    .bind(&public_id).bind(assignment_id).bind(class_id).bind(draft.open_at).bind(draft.due_at).bind(draft.allow_late)
    .bind(draft.allow_resubmit).execute(&mut *tx).await?.last_insert_id();
    pending.retain_on_commit();
    tx.commit().await?;
    record_audit(
        &state.db,
        Some(auth.user_id),
        "ESSAY_SAVE",
        Some("AssignmentPublication"),
        Some(id),
        json!({"status":"DRAFT"}),
        None,
        None,
    )
    .await;
    Ok(Json(ApiResponse::ok(
        json!({"public_id":public_id,"status":"DRAFT"}),
    )))
}

#[derive(Serialize, FromRow)]
struct EssayListRow {
    public_id: String,
    class_name: String,
    title: String,
    description: Option<String>,
    instructions: Option<String>,
    status: String,
    max_score: Decimal,
    open_at: Option<DateTime<Utc>>,
    due_at: Option<DateTime<Utc>>,
    allow_late: bool,
    allow_resubmit: bool,
    can_manage: bool,
    submitted_count: i64,
    graded_count: i64,
    my_submission_status: Option<String>,
    my_score: Option<Decimal>,
    #[serde(skip)]
    attachments: Option<DbJson<Vec<Attachment>>>,
}

async fn list(
    State(state): State<AppState>,
    auth: AuthContext,
    Query(filter): Query<AssignmentFilter>,
) -> AppResult<impl IntoResponse> {
    let class = filter.class_public_id.as_deref();
    if class.is_some_and(|id| !is_valid_public_id(id)) {
        return Err(AppError::NotFound("Không tìm thấy lớp học.".into()));
    }
    let is_teacher = auth.require_role("teacher").is_ok();
    let rows = if is_teacher {
        sqlx::query_as::<_, EssayListRow>(
            "SELECT ap.public_id, c.name AS class_name, a.title, a.description, a.instructions,
                    ap.status, a.max_score, ap.open_at, ap.due_at,
                    (ap.allow_late <> 0) AS allow_late, (ap.allow_resubmit <> 0) AS allow_resubmit,
                    a.owner_teacher_id = ? AS can_manage,
                    (SELECT COUNT(*) FROM submissions s WHERE s.assignment_publication_id = ap.id AND s.deleted_at IS NULL) AS submitted_count,
                    (SELECT COUNT(*) FROM submissions s WHERE s.assignment_publication_id = ap.id AND s.deleted_at IS NULL AND s.result_published_at IS NOT NULL) AS graded_count,
                    NULL AS my_submission_status,
                    NULL AS my_score,
                    a.attachments
             FROM assignment_publications ap JOIN assignments a ON a.id = ap.assignment_id
             JOIN classes c ON c.id = ap.class_id WHERE a.type = 'ESSAY'
               AND (? IS NULL OR c.public_id = ?)
               AND (c.workspace_id IS NULL OR c.workspace_id = ?)
               AND (c.owner_teacher_id = ? OR EXISTS (SELECT 1 FROM class_members cm WHERE cm.class_id = c.id
                    AND cm.user_id = ? AND cm.status = 'ACTIVE' AND cm.role IN ('OWNER','TEACHER','ASSISTANT')))
             ORDER BY ap.created_at DESC, ap.public_id DESC",
        )
        .bind(auth.user_id).bind(class).bind(class).bind(auth.active_workspace_id).bind(auth.user_id).bind(auth.user_id)
        .fetch_all(&state.db).await?
    } else {
        auth.require_role("student")?;
        sqlx::query_as::<_, EssayListRow>(
            "SELECT ap.public_id, c.name AS class_name, a.title, a.description, a.instructions,
                    ap.status, a.max_score, ap.open_at, ap.due_at,
                    (ap.allow_late <> 0) AS allow_late, (ap.allow_resubmit <> 0) AS allow_resubmit,
                    FALSE AS can_manage,
                    0 AS submitted_count,
                    0 AS graded_count,
                    s.status AS my_submission_status,
                    CASE WHEN s.result_published_at IS NOT NULL THEN s.score ELSE NULL END AS my_score,
                    a.attachments
             FROM assignment_publications ap JOIN assignments a ON a.id = ap.assignment_id
             JOIN classes c ON c.id = ap.class_id
             JOIN class_members cm ON cm.class_id = c.id AND cm.user_id = ? AND cm.role = 'STUDENT' AND cm.status = 'ACTIVE'
             LEFT JOIN submissions s ON s.assignment_publication_id = ap.id AND s.student_id = ? AND s.deleted_at IS NULL
             WHERE a.type = 'ESSAY' AND ap.status IN ('PUBLISHED', 'CLOSED') AND c.status = 'ACTIVE'
               AND (? IS NULL OR c.public_id = ?)
             ORDER BY ap.created_at DESC, ap.public_id DESC",
        )
        .bind(auth.user_id).bind(auth.user_id).bind(class).bind(class)
        .fetch_all(&state.db).await?
    };
    let data: Vec<Value> = rows
        .into_iter()
        .map(|mut row| {
            let attachments = links(row.attachments.take());
            json!({"essay": row, "prompt_files": attachments})
        })
        .collect();
    Ok((
        [(CACHE_CONTROL, "private, no-store")],
        Json(ApiResponse::ok(data)),
    ))
}

#[derive(Deserialize, Validate)]
struct UpdateDraftRequest {
    #[validate(length(min = 3, max = 200))]
    title: String,
    #[validate(length(max = 20000))]
    description: Option<String>,
    #[validate(length(max = 20000))]
    instructions: Option<String>,
    max_score: Decimal,
    open_at: DateTime<Utc>,
    due_at: DateTime<Utc>,
    allow_late: bool,
    allow_resubmit: bool,
}

async fn update_draft(
    State(state): State<AppState>,
    auth: AuthContext,
    Path(public_id): Path<String>,
    Json(payload): Json<UpdateDraftRequest>,
) -> AppResult<Json<ApiResponse<Value>>> {
    auth.require_role("teacher")?;
    payload
        .validate()
        .map_err(|_| AppError::Validation("Thông tin bài tự luận không hợp lệ.".into()))?;
    if payload.max_score <= Decimal::ZERO
        || payload.max_score > Decimal::from(1000)
        || payload.due_at <= payload.open_at
    {
        return Err(AppError::Validation(
            "Thang điểm hoặc thời hạn không hợp lệ.".into(),
        ));
    }
    let mut tx = state.db.begin().await?;
    let (pub_id, assign_id, status): (u64, u64, String) = sqlx::query_as(
        "SELECT ap.id, ap.assignment_id, ap.status FROM assignment_publications ap
         JOIN assignments a ON a.id = ap.assignment_id
         JOIN classes c ON c.id = ap.class_id
         WHERE ap.public_id = ? AND a.type = 'ESSAY' AND a.owner_teacher_id = ?
           AND (c.workspace_id IS NULL OR c.workspace_id = ?) FOR UPDATE OF ap",
    )
    .bind(&public_id)
    .bind(auth.user_id)
    .bind(auth.active_workspace_id)
    .fetch_optional(&mut *tx)
    .await?
    .ok_or_else(missing)?;
    if status != "DRAFT" {
        return Err(AppError::Conflict(
            "Chỉ có thể chỉnh sửa bài tự luận ở trạng thái Bản nháp.".into(),
        ));
    }
    sqlx::query("UPDATE assignments SET title = ?, description = ?, instructions = ?, max_score = ?, updated_at = NOW() WHERE id = ?")
        .bind(payload.title.trim())
        .bind(payload.description.as_deref().map(str::trim))
        .bind(payload.instructions.as_deref().map(str::trim))
        .bind(payload.max_score)
        .bind(assign_id)
        .execute(&mut *tx)
        .await?;
    sqlx::query("UPDATE assignment_publications SET open_at = ?, due_at = ?, allow_late = ?, allow_resubmit = ?, updated_at = NOW() WHERE id = ?")
        .bind(payload.open_at)
        .bind(payload.due_at)
        .bind(payload.allow_late)
        .bind(payload.allow_resubmit)
        .bind(pub_id)
        .execute(&mut *tx)
        .await?;
    tx.commit().await?;
    Ok(Json(ApiResponse::ok(json!({"updated": true}))))
}

async fn delete_essay(
    State(state): State<AppState>,
    auth: AuthContext,
    Path(public_id): Path<String>,
) -> AppResult<Json<ApiResponse<Value>>> {
    auth.require_role("teacher")?;
    let mut tx = state.db.begin().await?;
    let (pub_id, assign_id): (u64, u64) = sqlx::query_as(
        "SELECT ap.id, ap.assignment_id FROM assignment_publications ap
         JOIN assignments a ON a.id = ap.assignment_id
         JOIN classes c ON c.id = ap.class_id
         WHERE ap.public_id = ? AND a.type = 'ESSAY' AND a.owner_teacher_id = ?
           AND (c.workspace_id IS NULL OR c.workspace_id = ?) FOR UPDATE OF ap",
    )
    .bind(&public_id)
    .bind(auth.user_id)
    .bind(auth.active_workspace_id)
    .fetch_optional(&mut *tx)
    .await?
    .ok_or_else(missing)?;
    let sub_count: i64 =
        sqlx::query_scalar("SELECT COUNT(*) FROM submissions WHERE assignment_publication_id = ?")
            .bind(pub_id)
            .fetch_one(&mut *tx)
            .await?;
    if sub_count > 0 {
        return Err(AppError::Conflict(
            "Không thể xóa bài tự luận đã có bài nộp.".into(),
        ));
    }
    sqlx::query("DELETE FROM assignment_publications WHERE id = ?")
        .bind(pub_id)
        .execute(&mut *tx)
        .await?;
    sqlx::query("DELETE FROM assignments WHERE id = ?")
        .bind(assign_id)
        .execute(&mut *tx)
        .await?;
    tx.commit().await?;
    Ok(Json(ApiResponse::ok(json!({"deleted": true}))))
}

#[derive(Deserialize)]
struct Transition {
    status: String,
}

async fn transition(
    State(state): State<AppState>,
    auth: AuthContext,
    Path(public_id): Path<String>,
    Json(payload): Json<Transition>,
) -> AppResult<Json<ApiResponse<Value>>> {
    auth.require_role("teacher")?;
    let previous = match payload.status.as_str() {
        "PUBLISHED" => "DRAFT",
        "CLOSED" => "PUBLISHED",
        _ => {
            return Err(AppError::Validation(
                "Trạng thái bài tự luận không hợp lệ.".into(),
            ));
        }
    };
    let mut tx = state.db.begin().await?;
    let (id, current): (u64, String) = sqlx::query_as(
        "SELECT ap.id, ap.status FROM assignment_publications ap JOIN assignments a ON a.id = ap.assignment_id
         JOIN classes c ON c.id = ap.class_id WHERE ap.public_id = ? AND a.type = 'ESSAY' AND a.owner_teacher_id = ?
           AND (c.workspace_id IS NULL OR c.workspace_id = ?)
           AND (c.owner_teacher_id = ? OR EXISTS (SELECT 1 FROM class_members cm WHERE cm.class_id = c.id
                AND cm.user_id = ? AND cm.status = 'ACTIVE' AND cm.role IN ('OWNER','TEACHER','ASSISTANT'))) FOR UPDATE OF ap",
    )
    .bind(&public_id).bind(auth.user_id).bind(auth.active_workspace_id).bind(auth.user_id).bind(auth.user_id)
    .fetch_optional(&mut *tx).await?.ok_or_else(missing)?;
    if current != previous {
        return Err(AppError::Conflict(
            "Trạng thái bài tự luận đã thay đổi. Vui lòng tải lại.".into(),
        ));
    }
    sqlx::query("UPDATE assignment_publications SET status = ?, updated_at = NOW() WHERE id = ?")
        .bind(&payload.status)
        .bind(id)
        .execute(&mut *tx)
        .await?;
    tx.commit().await?;
    record_audit(
        &state.db,
        Some(auth.user_id),
        "ESSAY_STATUS",
        Some("AssignmentPublication"),
        Some(id),
        json!({"status":payload.status}),
        None,
        None,
    )
    .await;
    Ok(Json(ApiResponse::ok(
        json!({"public_id":public_id,"status":payload.status}),
    )))
}

#[derive(FromRow)]
struct GradeTarget {
    id: u64,
    max_score: Decimal,
    owner: String,
    draft_score: Option<Decimal>,
}

async fn lock_grade(
    db: &mut MySqlConnection,
    auth: &AuthContext,
    public_id: &str,
) -> AppResult<GradeTarget> {
    let publication: u64 = sqlx::query_scalar(
        "SELECT ap.id FROM submissions s JOIN assignment_publications ap ON ap.id = s.assignment_publication_id
         JOIN assignments a ON a.id = ap.assignment_id JOIN classes c ON c.id = ap.class_id
         WHERE s.public_id = ? AND s.deleted_at IS NULL AND a.type = 'ESSAY'
           AND (c.workspace_id IS NULL OR c.workspace_id = ?)
           AND (c.owner_teacher_id = ? OR EXISTS (SELECT 1 FROM class_members cm WHERE cm.class_id = c.id
                AND cm.user_id = ? AND cm.status = 'ACTIVE' AND cm.role IN ('OWNER','TEACHER','ASSISTANT'))) FOR UPDATE OF ap",
    )
    .bind(public_id).bind(auth.active_workspace_id).bind(auth.user_id).bind(auth.user_id)
    .fetch_optional(&mut *db).await?.ok_or_else(missing)?;
    sqlx::query_as(
        "SELECT s.id, a.max_score, u.public_id AS owner, s.draft_score FROM submissions s
         JOIN assignment_publications ap ON ap.id = s.assignment_publication_id
         JOIN assignments a ON a.id = ap.assignment_id JOIN users u ON u.id = a.owner_teacher_id
         WHERE ap.id = ? AND s.public_id = ? AND s.deleted_at IS NULL FOR UPDATE OF s",
    )
    .bind(publication)
    .bind(public_id)
    .fetch_optional(db)
    .await?
    .ok_or_else(missing)
}

#[derive(Deserialize)]
struct DraftGrade {
    score: Decimal,
    feedback: Option<String>,
    expected_version: u32,
}

async fn draft_grade(
    State(state): State<AppState>,
    auth: AuthContext,
    Path(public_id): Path<String>,
    form: Multipart,
) -> AppResult<Json<ApiResponse<Value>>> {
    auth.require_role("teacher")?;
    let (grade, files) = read_form::<DraftGrade>(form).await?;
    if grade
        .feedback
        .as_deref()
        .is_some_and(|feedback| feedback.chars().count() > 20_000)
    {
        return Err(AppError::Validation(
            "Nhận xét dài quá 20.000 ký tự.".into(),
        ));
    }
    files::scan_files(&state, &files).await?;
    let mut tx = state.db.begin().await?;
    let target = lock_grade(&mut tx, &auth, &public_id).await?;
    let version: i64 = sqlx::query_scalar("SELECT COALESCE(MAX(version),0) FROM submission_files WHERE submission_id = ? AND archived_at IS NULL")
        .bind(target.id).fetch_one(&mut *tx).await?;
    if i64::from(grade.expected_version) != version {
        return Err(AppError::Conflict(
            "Học sinh đã thay đổi bài nộp. Vui lòng mở lại bài trước khi chấm.".into(),
        ));
    }
    if grade.score < Decimal::ZERO || grade.score > target.max_score {
        return Err(AppError::Validation(
            "Điểm vượt quá thang điểm của bài tự luận.".into(),
        ));
    }
    let mut pending = PendingFiles::default();
    let attachments = store_attachments(
        &mut tx,
        &state,
        auth.user_id,
        &target.owner,
        &mut pending,
        &files,
    )
    .await?;
    sqlx::query(
        "UPDATE submissions SET draft_score = ?, draft_feedback = ?,
               draft_feedback_files = COALESCE(?, draft_feedback_files), updated_at = NOW() WHERE id = ?",
    )
    .bind(grade.score).bind(grade.feedback).bind((!attachments.is_empty()).then_some(DbJson(attachments)))
    .bind(target.id).execute(&mut *tx).await?;
    pending.retain_on_commit();
    tx.commit().await?;
    record_audit(
        &state.db,
        Some(auth.user_id),
        "ESSAY_GRADE_DRAFT",
        Some("Submission"),
        Some(target.id),
        json!({"score":grade.score}),
        None,
        None,
    )
    .await;
    Ok(Json(ApiResponse::ok(
        json!({"public_id":public_id,"draft_score":grade.score}),
    )))
}

async fn publish_grade(
    State(state): State<AppState>,
    auth: AuthContext,
    Path(public_id): Path<String>,
) -> AppResult<Json<ApiResponse<Value>>> {
    auth.require_role("teacher")?;
    let mut tx = state.db.begin().await?;
    let target = lock_grade(&mut tx, &auth, &public_id).await?;
    let score = target
        .draft_score
        .ok_or_else(|| AppError::Conflict("Cần lưu điểm nháp trước khi công bố.".into()))?;
    sqlx::query(
        "UPDATE submissions SET score = draft_score, feedback = draft_feedback, feedback_files = draft_feedback_files,
               status = 'GRADED', graded_by = ?, graded_at = NOW(), result_published_at = NOW(), updated_at = NOW()
         WHERE id = ?",
    )
    .bind(auth.user_id).bind(target.id).execute(&mut *tx).await?;
    tx.commit().await?;
    record_audit(
        &state.db,
        Some(auth.user_id),
        "ESSAY_GRADE_PUBLISH",
        Some("Submission"),
        Some(target.id),
        json!({"score":score}),
        None,
        None,
    )
    .await;
    Ok(Json(ApiResponse::ok(
        json!({"public_id":public_id,"score":score}),
    )))
}

async fn prompt_file(
    State(state): State<AppState>,
    auth: AuthContext,
    Path((public_id, index)): Path<(String, usize)>,
    headers: HeaderMap,
) -> AppResult<impl IntoResponse> {
    let mut conn = state.db.acquire().await?;
    let (owner_id, owner, attachments): (u64, String, Option<DbJson<Vec<Attachment>>>) = sqlx::query_as(
        "SELECT a.owner_teacher_id, u.public_id, a.attachments FROM assignment_publications ap JOIN assignments a ON a.id = ap.assignment_id
         JOIN users u ON u.id = a.owner_teacher_id JOIN classes c ON c.id = ap.class_id
         WHERE ap.public_id = ? AND a.type IN ('HOMEWORK', 'ESSAY')
           AND ((? AND (c.workspace_id IS NULL OR c.workspace_id = ?) AND (c.owner_teacher_id = ? OR EXISTS (
                SELECT 1 FROM class_members cm WHERE cm.class_id = c.id AND cm.user_id = ? AND cm.status = 'ACTIVE'
                  AND cm.role IN ('OWNER','TEACHER','ASSISTANT'))))
             OR (? AND (ap.status = 'PUBLISHED' OR (ap.status = 'CLOSED' AND a.type = 'ESSAY'))
                 AND EXISTS(SELECT 1 FROM class_members cm WHERE cm.class_id = c.id AND cm.user_id = ?
                           AND cm.status = 'ACTIVE' AND cm.role = 'STUDENT')
                 AND (ap.assignment_scope IS NULL OR ap.assignment_scope = 'all'
                    OR EXISTS(SELECT 1 FROM assignment_publication_students aps
                              WHERE aps.assignment_publication_id = ap.id AND aps.student_id = ?))))",
    )
    .bind(public_id).bind(auth.require_role("teacher").is_ok()).bind(auth.active_workspace_id)
    .bind(auth.user_id).bind(auth.user_id).bind(auth.require_role("student").is_ok())
    .bind(auth.user_id).bind(auth.user_id).fetch_optional(&mut *conn).await?.ok_or_else(missing)?;
    let file = attachments
        .as_ref()
        .and_then(|files| files.0.get(index))
        .ok_or_else(missing)?;
    if let Some(id) = file
        .teacher_file_public_id
        .as_deref()
        .filter(|id| is_valid_public_id(id))
    {
        return crate::modules::resources::storage::linked_teacher_file(
            &state, conn, owner_id, id, &headers, false,
        )
        .await;
    }
    if let Some(key) = file.path.as_deref().filter(|key| {
        key.strip_prefix(&format!("assignments/{owner}/"))
            .is_some_and(crate::modules::resources::storage::valid_storage_key)
    }) && let Some(binary) = crate::integrations::google_drive::objects::managed_binary(
        &mut conn,
        key,
        owner_id,
        &file.name,
        file.mime.as_deref().unwrap_or("application/octet-stream"),
        file.size.unwrap_or_default(),
    )
    .await?
    {
        drop(conn);
        return binary.open(&state, &headers, false).await;
    }
    drop(conn);
    serve_attachment(&state, &owner, attachments, index, headers).await
}

async fn feedback_file(
    State(state): State<AppState>,
    auth: AuthContext,
    Path((public_id, index)): Path<(String, usize)>,
    headers: HeaderMap,
) -> AppResult<impl IntoResponse> {
    let student = auth.require_role("student").is_ok();
    let (owner, attachments): (String, Option<DbJson<Vec<Attachment>>>) = sqlx::query_as(
        "SELECT u.public_id, CASE WHEN ? THEN s.feedback_files ELSE COALESCE(s.draft_feedback_files, s.feedback_files) END
         FROM submissions s JOIN assignment_publications ap ON ap.id = s.assignment_publication_id
         JOIN assignments a ON a.id = ap.assignment_id JOIN users u ON u.id = a.owner_teacher_id
         JOIN classes c ON c.id = ap.class_id WHERE s.public_id = ? AND s.deleted_at IS NULL AND a.type = 'ESSAY'
           AND ((? AND (c.workspace_id IS NULL OR c.workspace_id = ?) AND (c.owner_teacher_id = ? OR EXISTS (
                SELECT 1 FROM class_members cm WHERE cm.class_id = c.id AND cm.user_id = ? AND cm.status = 'ACTIVE'
                  AND cm.role IN ('OWNER','TEACHER','ASSISTANT'))))
             OR (? AND s.student_id = ? AND s.result_published_at IS NOT NULL AND ap.status IN ('PUBLISHED','CLOSED')
                 AND EXISTS(SELECT 1 FROM class_members cm WHERE cm.class_id = c.id AND cm.user_id = s.student_id
                           AND cm.status = 'ACTIVE' AND cm.role = 'STUDENT')
                 AND (ap.assignment_scope IS NULL OR ap.assignment_scope = 'all'
                    OR EXISTS(SELECT 1 FROM assignment_publication_students aps
                              WHERE aps.assignment_publication_id = ap.id AND aps.student_id = s.student_id))))",
    )
    .bind(student).bind(public_id).bind(auth.require_role("teacher").is_ok()).bind(auth.active_workspace_id)
    .bind(auth.user_id).bind(auth.user_id).bind(student).bind(auth.user_id)
    .fetch_optional(&state.db).await?.ok_or_else(missing)?;
    serve_attachment(&state, &owner, attachments, index, headers).await
}

async fn serve_attachment(
    state: &AppState,
    owner: &str,
    attachments: Option<DbJson<Vec<Attachment>>>,
    index: usize,
    headers: HeaderMap,
) -> AppResult<axum::response::Response> {
    let owned = attachments.ok_or_else(missing)?;
    let file = owned.0.get(index).ok_or_else(missing)?;
    let key = file.path.as_deref().ok_or_else(missing)?;
    files::serve_private(
        &state.config.storage_dir,
        &format!("assignments/{owner}"),
        key,
        &file.name,
        headers,
    )
    .await
}

fn missing() -> AppError {
    AppError::NotFound("Không tìm thấy bài tự luận hoặc bạn không có quyền truy cập.".into())
}

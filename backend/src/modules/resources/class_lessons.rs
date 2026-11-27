use crate::app::AppState;
use crate::error::{AppError, AppResult};
use crate::integrations::google_drive::objects::{managed_binary, previewable};
use crate::modules::auth::AuthContext;
use crate::shared::{ApiResponse, is_valid_public_id, new_public_id};
use axum::extract::{Path, Query, State};
use axum::http::HeaderMap;
use axum::http::header::CACHE_CONTROL;
use axum::response::IntoResponse;
use axum::routing::{get, post};
use axum::{Json, Router};
use chrono::NaiveDate;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sqlx::{FromRow, MySql, MySqlConnection, QueryBuilder};

pub(super) fn router() -> Router<AppState> {
    Router::new()
        .route("/api/v1/classes/{class}/lessons", post(create))
        .route(
            "/api/v1/classes/{class}/lessons/{lesson}",
            get(show).patch(update),
        )
        .route(
            "/api/v1/classes/{class}/lessons/{lesson}/attachments/{index}",
            get(attachment),
        )
}

#[derive(FromRow)]
pub(super) struct MaterialScope {
    pub(super) id: u64,
    pub(super) staff: bool,
}

pub(super) async fn material_scope(
    conn: &mut MySqlConnection,
    auth: &AuthContext,
    class: &str,
    lock: bool,
) -> AppResult<MaterialScope> {
    if !is_valid_public_id(class) {
        return Err(AppError::NotFound("Không tìm thấy lớp học.".into()));
    }
    let staff = auth.require_role("teacher").is_ok();
    if !staff {
        auth.require_role("student")?;
    }
    let mut query = QueryBuilder::<MySql>::new("SELECT c.id, ");
    query
        .push_bind(staff)
        .push(
            " AS staff FROM classes c
        LEFT JOIN class_members m ON m.class_id = c.id AND m.status = 'ACTIVE' AND m.user_id = ",
        )
        .push_bind(auth.user_id)
        .push(" WHERE c.public_id = ")
        .push_bind(class);
    if staff {
        query
            .push(" AND (c.workspace_id IS NULL OR c.workspace_id = ")
            .push_bind(auth.active_workspace_id)
            .push(") AND (c.owner_teacher_id = ")
            .push_bind(auth.user_id)
            .push(" OR m.role IN ('OWNER','TEACHER','ASSISTANT'))");
    } else {
        query.push(" AND m.role = 'STUDENT'");
    }
    if lock {
        query.push(" FOR UPDATE");
    }
    query
        .build_query_as()
        .fetch_optional(conn)
        .await?
        .ok_or_else(|| AppError::Forbidden("Bạn không có quyền xem học liệu của lớp.".into()))
}

#[derive(Deserialize)]
struct WriteLesson {
    title: String,
    description: Option<String>,
    topic: Option<String>,
    teaching_date: NaiveDate,
    content: String,
    video_url: Option<String>,
    status: LessonStatus,
}

#[derive(Deserialize, PartialEq)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
enum LessonStatus {
    Draft,
    Published,
}

impl LessonStatus {
    fn as_str(&self) -> &'static str {
        match self {
            Self::Draft => "DRAFT",
            Self::Published => "PUBLISHED",
        }
    }
}

fn field(value: &Option<String>) -> Option<&str> {
    value
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
}

fn public_video(url: &str) -> Option<reqwest::Url> {
    let normalized;
    let url = if url.starts_with("//") {
        normalized = format!("https:{url}");
        normalized.as_str()
    } else if matches!(
        url.split('/')
            .next()
            .unwrap_or("")
            .trim_start_matches("www."),
        "youtube.com" | "youtu.be" | "vimeo.com" | "drive.google.com"
    ) {
        normalized = format!("https://{url}");
        normalized.as_str()
    } else {
        url
    };
    let url = reqwest::Url::parse(url).ok()?;
    (matches!(url.scheme(), "http" | "https")
        && url.username().is_empty()
        && url.password().is_none())
    .then_some(url)
}

impl WriteLesson {
    fn blocks(&self, previous: Vec<Value>) -> AppResult<Vec<Value>> {
        let title = self.title.trim();
        let content = self.content.trim();
        let video = field(&self.video_url);
        if !(3..=200).contains(&title.chars().count())
            || content.chars().count() < 5
            || field(&self.description).is_some_and(|value| value.chars().count() > 1000)
            || field(&self.topic).is_some_and(|value| value.chars().count() > 100)
            || video.is_some_and(|value| public_video(value).is_none())
        {
            return Err(AppError::Validation(
                "Kiểm tra tiêu đề, nội dung, mô tả, chủ đề và liên kết bài giảng.".into(),
            ));
        }
        let mut blocks = vec![json!({"type":"content", "content":content})];
        if let Some(url) = video {
            blocks.push(json!({"type":"video_url", "content":url}));
        }
        blocks.extend(previous.into_iter().filter(|block| {
            !matches!(
                block["type"].as_str(),
                Some("content" | "text" | "heading" | "video_url")
            )
        }));
        Ok(blocks)
    }
}

pub(super) async fn ensure_publication(
    conn: &mut MySqlConnection,
    class: u64,
    lesson: u64,
) -> AppResult<()> {
    sqlx::query(
        "INSERT INTO class_lesson_publications (class_id, lesson_id, published_at, is_pinned, created_at, updated_at)
         VALUES (?, ?, NOW(), 0, NOW(), NOW()) ON DUPLICATE KEY UPDATE updated_at = NOW()",
    ).bind(class).bind(lesson).execute(conn).await?;
    Ok(())
}

async fn create(
    State(state): State<AppState>,
    auth: AuthContext,
    Path(class): Path<String>,
    Json(payload): Json<WriteLesson>,
) -> AppResult<Json<ApiResponse<String>>> {
    auth.require_role("teacher")?;
    let blocks = payload.blocks(vec![])?;
    let mut tx = state.db.begin().await?;
    let scope = material_scope(&mut tx, &auth, &class, true).await?;
    let public_id = new_public_id();
    let lesson = sqlx::query(
        "INSERT INTO lessons (public_id, owner_teacher_id, workspace_id, type, title, description,
                              topic, teaching_date, blocks, status, created_at, updated_at)
         SELECT ?, ?, c.workspace_id, 'LESSON', ?, ?, ?, ?, ?, ?, NOW(), NOW()
         FROM classes c WHERE c.id = ?",
    )
    .bind(&public_id)
    .bind(auth.user_id)
    .bind(payload.title.trim())
    .bind(field(&payload.description))
    .bind(field(&payload.topic))
    .bind(payload.teaching_date)
    .bind(sqlx::types::Json(blocks))
    .bind(payload.status.as_str())
    .bind(scope.id)
    .execute(&mut *tx)
    .await?
    .last_insert_id();
    if payload.status == LessonStatus::Published {
        ensure_publication(&mut tx, scope.id, lesson).await?;
    }
    tx.commit().await?;
    Ok(Json(ApiResponse::ok(public_id)))
}

#[derive(FromRow)]
struct LessonRow {
    id: u64,
    owner_teacher_id: u64,
    owner_public_id: String,
    public_id: String,
    title: String,
    description: Option<String>,
    topic: Option<String>,
    teaching_date: Option<NaiveDate>,
    status: String,
    can_edit: bool,
    blocks: Option<String>,
}

async fn lesson_in_class(
    conn: &mut MySqlConnection,
    scope: &MaterialScope,
    auth: &AuthContext,
    public_id: &str,
    lock: bool,
) -> AppResult<LessonRow> {
    let not_found = || AppError::NotFound("Không tìm thấy bài giảng trong lớp.".into());
    if !is_valid_public_id(public_id) {
        return Err(not_found());
    }
    let mut query = QueryBuilder::<MySql>::new(
        "SELECT l.id, l.owner_teacher_id, owner.public_id AS owner_public_id,
                l.public_id, l.title, l.description, l.topic, l.teaching_date, l.status, l.blocks,
                (l.owner_teacher_id = ",
    );
    query
        .push_bind(auth.user_id)
        .push(" AND ")
        .push_bind(scope.staff)
        .push(
            " AND (l.workspace_id IS NULL OR l.workspace_id <=> c.workspace_id))
         AS can_edit FROM class_lesson_publications p JOIN lessons l ON l.id = p.lesson_id
         JOIN users owner ON owner.id = l.owner_teacher_id
         JOIN classes c ON c.id = p.class_id
         WHERE l.deleted_at IS NULL AND p.class_id = ",
        )
        .push_bind(scope.id)
        .push(" AND l.public_id = ")
        .push_bind(public_id);
    if !scope.staff {
        query.push(" AND l.status = 'PUBLISHED'");
    }
    if lock {
        query.push(" FOR UPDATE");
    }
    query
        .build_query_as()
        .fetch_optional(conn)
        .await?
        .ok_or_else(not_found)
}

fn parse_blocks(raw: Option<&str>) -> Result<Vec<Value>, serde_json::Error> {
    raw.filter(|value| !value.trim().is_empty())
        .map(serde_json::from_str)
        .unwrap_or_else(|| Ok(vec![]))
}

#[derive(Serialize)]
struct Attachment {
    index: usize,
    name: String,
    preview: bool,
}

fn attachment_path<'a>(block: &'a Value, owner: &str) -> Option<&'a str> {
    let path = block["path"].as_str()?;
    let suffix = path.strip_prefix(&format!("lessons/{owner}/"))?;
    (block["type"].as_str() == Some("attachment")
        && super::storage::valid_storage_key(suffix)
        && !suffix.contains(".."))
    .then_some(path)
}

#[derive(Deserialize)]
struct FileMode {
    download: Option<bool>,
}

async fn attachment(
    State(state): State<AppState>,
    auth: AuthContext,
    Path((class, lesson, index)): Path<(String, String, usize)>,
    Query(mode): Query<FileMode>,
    headers: HeaderMap,
) -> AppResult<impl IntoResponse> {
    let missing = || AppError::NotFound("Không tìm thấy tệp của bài giảng.".into());
    let mut conn = state.db.acquire().await?;
    let scope = material_scope(&mut conn, &auth, &class, false).await?;
    let row = lesson_in_class(&mut conn, &scope, &auth, &lesson, false).await?;
    let blocks = parse_blocks(row.blocks.as_deref()).map_err(|_| missing())?;
    let block = blocks.get(index).ok_or_else(missing)?;
    let key = attachment_path(block, &row.owner_public_id).ok_or_else(missing)?;
    let name = block["name"].as_str().unwrap_or("Bài giảng");
    let mime = block["mime"].as_str().unwrap_or("application/octet-stream");
    let size = block["size"].as_u64().unwrap_or_default();
    let file = managed_binary(&mut conn, key, row.owner_teacher_id, name, mime, size).await?;
    drop(conn);
    let inline = !mode.download.unwrap_or(false);
    match file {
        Some(file) => file.open(&state, &headers, inline).await,
        None => super::storage::local_binary(&state, &headers, key, name, mime, size, inline).await,
    }
}

#[derive(Serialize)]
struct Detail {
    public_id: String,
    title: String,
    description: Option<String>,
    topic: Option<String>,
    teaching_date: Option<NaiveDate>,
    status: String,
    can_edit: bool,
    content: String,
    video_url: Option<String>,
    attachments: Vec<Attachment>,
}

async fn show(
    State(state): State<AppState>,
    auth: AuthContext,
    Path((class, lesson)): Path<(String, String)>,
) -> AppResult<impl IntoResponse> {
    let mut conn = state.db.acquire().await?;
    let scope = material_scope(&mut conn, &auth, &class, false).await?;
    let row = lesson_in_class(&mut conn, &scope, &auth, &lesson, false).await?;
    let blocks = parse_blocks(row.blocks.as_deref()).map_err(|_| {
        AppError::Conflict("Nội dung lưu trước đây của bài giảng không đọc được.".into())
    })?;
    let mut fragments = Vec::new();
    let mut video_url = None;
    for block in &blocks {
        let Some(content) = block["content"].as_str() else {
            continue;
        };
        match block["type"].as_str() {
            Some("content" | "text") => fragments.push(content.to_owned()),
            Some("heading") => fragments.push(format!("### {content}")),
            Some("video_url") => {
                video_url = public_video(content.trim()).map(|url| url.to_string());
            }
            _ => {}
        }
    }
    let attachments = blocks
        .iter()
        .enumerate()
        .filter(|(_, block)| attachment_path(block, &row.owner_public_id).is_some())
        .map(|(index, block)| Attachment {
            index,
            name: block["name"].as_str().unwrap_or("Bài giảng").to_owned(),
            preview: block["mime"].as_str().is_some_and(previewable),
        })
        .collect();
    Ok((
        [(CACHE_CONTROL, "private, no-store")],
        Json(ApiResponse::ok(Detail {
            public_id: row.public_id,
            title: row.title,
            description: row.description,
            topic: row.topic,
            teaching_date: row.teaching_date,
            status: row.status,
            can_edit: row.can_edit,
            content: fragments.join("\n\n"),
            video_url,
            attachments,
        })),
    ))
}

async fn update(
    State(state): State<AppState>,
    auth: AuthContext,
    Path((class, lesson)): Path<(String, String)>,
    Json(payload): Json<WriteLesson>,
) -> AppResult<Json<ApiResponse<()>>> {
    auth.require_role("teacher")?;
    let mut tx = state.db.begin().await?;
    let scope = material_scope(&mut tx, &auth, &class, true).await?;
    let existing = lesson_in_class(&mut tx, &scope, &auth, &lesson, true).await?;
    if !existing.can_edit {
        return Err(AppError::Forbidden(
            "Chỉ người sở hữu được sửa bài giảng.".into(),
        ));
    }
    let previous = parse_blocks(existing.blocks.as_deref()).map_err(|_| {
        AppError::Conflict("Nội dung lưu trước đây của bài giảng không đọc được.".into())
    })?;
    let blocks = payload.blocks(previous)?;
    sqlx::query(
        "UPDATE lessons SET title = ?, description = ?, topic = ?, teaching_date = ?, blocks = ?, status = ?,
                            updated_at = NOW() WHERE id = ?",
    ).bind(payload.title.trim()).bind(field(&payload.description)).bind(field(&payload.topic))
     .bind(payload.teaching_date).bind(sqlx::types::Json(blocks)).bind(payload.status.as_str())
     .bind(existing.id).execute(&mut *tx).await?;
    tx.commit().await?;
    Ok(Json(ApiResponse::ok(())))
}

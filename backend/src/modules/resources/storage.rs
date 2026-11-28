use super::class_lessons::{ensure_publication, material_scope};
use crate::app::AppState;
use crate::error::{AppError, AppResult};
use crate::integrations::google_drive::objects::{StoredBinary, managed_binary, previewable};
use crate::integrations::google_drive::{parse_http_range, validate_upload_magic_bytes};
use crate::modules::auth::AuthContext;
use crate::security::audit::record_audit;
use crate::shared::{ApiResponse, is_valid_public_id, new_public_id};
use axum::Router;
use axum::body::Body;
use axum::extract::{DefaultBodyLimit, Multipart, Path, Query, State};
use axum::http::header::{
    ACCEPT_RANGES, CACHE_CONTROL, CONTENT_DISPOSITION, CONTENT_LENGTH, CONTENT_RANGE,
    CONTENT_SECURITY_POLICY, CONTENT_TYPE, RANGE, X_CONTENT_TYPE_OPTIONS,
};
use axum::http::{HeaderMap, HeaderValue, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::routing::{delete, get, patch, post};
use axum::{Json, body::Bytes};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use sqlx::FromRow;
use std::path::PathBuf;
use tokio::fs;
use tokio::io::{AsyncReadExt, AsyncSeekExt};

pub fn storage_router() -> Router<AppState> {
    Router::new()
        .route(
            "/api/v1/resources",
            get(list_resources).post(create_resource),
        )
        .route(
            "/api/v1/classes/{class_public_id}/materials",
            get(list_class_materials),
        )
        .route(
            "/api/v1/classes/{class_public_id}/lessons/{lesson_pub}/publish",
            post(publish_lesson).delete(unpublish_lesson),
        )
        .route(
            "/api/v1/classes/{class_public_id}/resources/{res_pub}/publish",
            post(publish_resource).delete(unpublish_resource),
        )
        .route(
            "/api/v1/classes/{class_public_id}/resources/{res_pub}/file",
            get(class_resource_file),
        )
        .route(
            "/api/v1/classes/{class_public_id}/resources/{res_pub}",
            patch(update_published_resource),
        )
        .route("/api/v1/files", get(list_teacher_files))
        .route(
            "/api/v1/files/upload",
            post(upload_teacher_file).layer(DefaultBodyLimit::max(52 * 1024 * 1024)),
        )
        .route("/api/v1/files/{public_id}", delete(delete_teacher_file))
        .route("/api/v1/files/{public_id}/download", get(download_file))
}

#[derive(Debug, Serialize, FromRow)]
pub struct ResourceDto {
    pub public_id: String,
    pub title: String,
    pub description: Option<String>,
    pub topic: Option<String>,
    pub subject: Option<String>,
    pub grade: Option<String>,
    pub file_name: String,
    pub mime_type: String,
    pub file_size_bytes: u64,
    pub is_private: i8,
    pub file_public_id: Option<String>,
}

pub async fn list_resources(
    State(state): State<AppState>,
    auth: AuthContext,
) -> AppResult<Json<ApiResponse<Vec<ResourceDto>>>> {
    auth.require_role("teacher")?;
    let rows = sqlx::query_as::<_, ResourceDto>(
        "SELECT r.public_id, r.title, r.description, r.topic, r.subject, r.grade,
                r.file_name, r.mime_type, r.file_size_bytes, r.is_private,
                tf.public_id AS file_public_id
         FROM resources r
         LEFT JOIN teacher_files tf ON tf.id = r.teacher_file_id
         WHERE r.owner_teacher_id = ? AND r.deleted_at IS NULL
           AND (? IS NULL OR r.workspace_id = ? OR r.workspace_id IS NULL)
         ORDER BY r.created_at DESC",
    )
    .bind(auth.user_id)
    .bind(auth.active_workspace_id)
    .bind(auth.active_workspace_id)
    .fetch_all(&state.db)
    .await?;

    Ok(Json(ApiResponse::ok(rows)))
}

#[derive(Debug, Deserialize)]
pub struct CreateResourceRequest {
    pub title: String,
    pub description: Option<String>,
    pub topic: Option<String>,
    pub subject: Option<String>,
    pub grade: Option<String>,
    pub teacher_file_public_id: Option<String>,
    pub is_private: Option<bool>,
}

pub async fn create_resource(
    State(state): State<AppState>,
    auth: AuthContext,
    Json(payload): Json<CreateResourceRequest>,
) -> AppResult<Json<ApiResponse<ResourceDto>>> {
    auth.require_role("teacher")?;
    let title = payload.title.trim();
    if !(2..=200).contains(&title.chars().count()) {
        return Err(AppError::Validation(
            "Tiêu đề tài liệu phải từ 2 đến 200 ký tự.".to_string(),
        ));
    }

    #[derive(FromRow)]
    struct FileMeta {
        id: u64,
        public_id: String,
        original_name: String,
        mime_type: String,
        file_size: u64,
        stored_name: String,
    }

    let file_meta = if let Some(ref tf_pub) = payload.teacher_file_public_id {
        if !is_valid_public_id(tf_pub) {
            return Err(AppError::Validation(
                "teacher_file_public_id không hợp lệ.".to_string(),
            ));
        }
        Some(
            sqlx::query_as::<_, FileMeta>(
                "SELECT id, public_id, original_name, mime_type, file_size, stored_name
                 FROM teacher_files WHERE public_id = ? AND teacher_id = ? AND deleted_at IS NULL
                   AND (workspace_id IS NULL OR workspace_id = ?) LIMIT 1",
            )
            .bind(tf_pub)
            .bind(auth.user_id)
            .bind(auth.active_workspace_id)
            .fetch_optional(&state.db)
            .await?
            .ok_or_else(|| AppError::NotFound("Không tìm thấy tệp của giáo viên.".to_string()))?,
        )
    } else {
        None
    };

    let public_id = new_public_id();
    let (tf_id, file_pub, file_name, mime_type, file_size, file_path) = match file_meta {
        Some(m) => (
            Some(m.id),
            Some(m.public_id),
            m.original_name,
            m.mime_type,
            m.file_size,
            m.stored_name,
        ),
        None => (
            None,
            None,
            format!("{title}.txt"),
            "text/plain".to_string(),
            0,
            String::new(),
        ),
    };
    let is_priv = i8::from(payload.is_private.unwrap_or(false));

    sqlx::query(
        "INSERT INTO resources (public_id, owner_teacher_id, workspace_id, teacher_file_id, title, description, topic, subject, grade, file_name, file_path, mime_type, file_size_bytes, is_private, created_at, updated_at)
         VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, NOW(), NOW())",
    )
    .bind(&public_id)
    .bind(auth.user_id)
    .bind(auth.active_workspace_id)
    .bind(tf_id)
    .bind(title)
    .bind(payload.description.as_deref())
    .bind(payload.topic.as_deref())
    .bind(payload.subject.as_deref())
    .bind(payload.grade.as_deref())
    .bind(&file_name)
    .bind(&file_path)
    .bind(&mime_type)
    .bind(file_size)
    .bind(is_priv)
    .execute(&state.db)
    .await?;

    Ok(Json(ApiResponse::ok(ResourceDto {
        public_id,
        title: title.to_string(),
        description: payload.description,
        topic: payload.topic,
        subject: payload.subject,
        grade: payload.grade,
        file_name,
        mime_type,
        file_size_bytes: file_size,
        is_private: is_priv,
        file_public_id: file_pub,
    })))
}

async fn ensure_class_teacher(
    db: &sqlx::MySqlPool,
    auth: &AuthContext,
    class_public_id: &str,
) -> AppResult<u64> {
    auth.require_role("teacher")?;
    let mut conn = db.acquire().await?;
    Ok(material_scope(&mut conn, auth, class_public_id, false)
        .await?
        .id)
}

pub async fn publish_lesson(
    State(state): State<AppState>,
    auth: AuthContext,
    Path((class_public_id, lesson_pub)): Path<(String, String)>,
) -> AppResult<Json<ApiResponse<Value>>> {
    let class_id = ensure_class_teacher(&state.db, &auth, &class_public_id).await?;
    if !is_valid_public_id(&lesson_pub) {
        return Err(AppError::NotFound("Không tìm thấy bài giảng.".to_string()));
    }
    let lesson_id: u64 = sqlx::query_scalar(
        "SELECT id FROM lessons WHERE public_id = ? AND owner_teacher_id = ? AND deleted_at IS NULL
         AND (workspace_id IS NULL OR workspace_id = ?) LIMIT 1",
    )
    .bind(&lesson_pub)
    .bind(auth.user_id)
    .bind(auth.active_workspace_id)
    .fetch_optional(&state.db)
    .await?
    .ok_or_else(|| AppError::NotFound("Không tìm thấy bài giảng.".to_string()))?;

    let mut conn = state.db.acquire().await?;
    ensure_publication(&mut conn, class_id, lesson_id).await?;

    Ok(Json(ApiResponse::ok(json!({ "published": true }))))
}

pub async fn publish_resource(
    State(state): State<AppState>,
    auth: AuthContext,
    Path((class_public_id, res_pub)): Path<(String, String)>,
) -> AppResult<Json<ApiResponse<Value>>> {
    let class_id = ensure_class_teacher(&state.db, &auth, &class_public_id).await?;
    if !is_valid_public_id(&res_pub) {
        return Err(AppError::NotFound("Không tìm thấy tài liệu.".to_string()));
    }
    let res_id: u64 = sqlx::query_scalar(
        "SELECT id FROM resources WHERE public_id = ? AND owner_teacher_id = ? AND deleted_at IS NULL
         AND (workspace_id IS NULL OR workspace_id = ?) LIMIT 1",
    )
    .bind(&res_pub)
    .bind(auth.user_id)
    .bind(auth.active_workspace_id)
    .fetch_optional(&state.db)
    .await?
    .ok_or_else(|| AppError::NotFound("Không tìm thấy tài liệu.".to_string()))?;

    sqlx::query(
        "INSERT INTO class_resource_publications (class_id, resource_id, published_at, is_pinned, created_at, updated_at)
         VALUES (?, ?, NOW(), 0, NOW(), NOW())
         ON DUPLICATE KEY UPDATE updated_at = NOW()",
    )
    .bind(class_id)
    .bind(res_id)
    .execute(&state.db)
    .await?;

    Ok(Json(ApiResponse::ok(json!({ "published": true }))))
}

async fn unpublish_lesson(
    State(state): State<AppState>,
    auth: AuthContext,
    Path((class, lesson)): Path<(String, String)>,
) -> AppResult<Json<ApiResponse<()>>> {
    unpublish(
        &state,
        &auth,
        &class,
        &lesson,
        "DELETE link FROM class_lesson_publications link JOIN lessons l ON l.id = link.lesson_id
         WHERE link.class_id = ? AND l.public_id = ?",
    )
    .await
}

async fn unpublish_resource(
    State(state): State<AppState>,
    auth: AuthContext,
    Path((class, resource)): Path<(String, String)>,
) -> AppResult<Json<ApiResponse<()>>> {
    unpublish(&state, &auth, &class, &resource,
        "DELETE link FROM class_resource_publications link JOIN resources r ON r.id = link.resource_id
         WHERE link.class_id = ? AND r.public_id = ?"
    ).await
}

async fn unpublish(
    state: &AppState,
    auth: &AuthContext,
    class: &str,
    public_id: &str,
    query: &'static str,
) -> AppResult<Json<ApiResponse<()>>> {
    let class_id = ensure_class_teacher(&state.db, auth, class).await?;
    let not_found = || AppError::NotFound("Không tìm thấy học liệu trong lớp.".into());
    if !is_valid_public_id(public_id) {
        return Err(not_found());
    }
    let result = sqlx::query(query)
        .bind(class_id)
        .bind(public_id)
        .execute(&state.db)
        .await?;
    if result.rows_affected() == 0 {
        return Err(not_found());
    }
    Ok(Json(ApiResponse::ok(())))
}

pub async fn list_class_materials(
    State(state): State<AppState>,
    auth: AuthContext,
    Path(class_public_id): Path<String>,
) -> AppResult<impl IntoResponse> {
    let mut conn = state.db.acquire().await?;
    let scope = material_scope(&mut conn, &auth, &class_public_id, false).await?;

    #[derive(Serialize, FromRow)]
    struct PubLessonRow {
        public_id: String,
        title: String,
        #[sqlx(rename = "type")]
        lesson_type: String,
        description: Option<String>,
        topic: Option<String>,
        status: String,
        teaching_date: Option<chrono::NaiveDate>,
        teacher_name: Option<String>,
        has_video: bool,
        attachment_count: i64,
        can_edit: bool,
        published_at: chrono::DateTime<chrono::Utc>,
    }

    let lessons = sqlx::query_as::<_, PubLessonRow>(
        "SELECT l.public_id, l.title, l.type, l.description, l.topic, l.status,
                l.teaching_date, owner.name AS teacher_name,
                (COALESCE(l.blocks, '') LIKE '%\"video_url\"%') AS has_video,
                CASE
                    WHEN l.blocks IS NULL OR l.blocks = '' THEN 0
                    ELSE CAST(ROUND((CHAR_LENGTH(l.blocks) - CHAR_LENGTH(REPLACE(l.blocks, '\"type\":\"attachment\"', ''))) / CHAR_LENGTH('\"type\":\"attachment\"')) AS SIGNED)
                       + CAST(ROUND((CHAR_LENGTH(l.blocks) - CHAR_LENGTH(REPLACE(l.blocks, '\"type\": \"attachment\"', ''))) / CHAR_LENGTH('\"type\": \"attachment\"')) AS SIGNED)
                END AS attachment_count,
                (? AND l.owner_teacher_id = ? AND (l.workspace_id IS NULL OR l.workspace_id <=> ?)) AS can_edit,
                clp.published_at
         FROM class_lesson_publications clp
         JOIN lessons l ON l.id = clp.lesson_id AND l.deleted_at IS NULL
         LEFT JOIN users owner ON owner.id = l.owner_teacher_id
         WHERE clp.class_id = ? AND (? OR l.status = 'PUBLISHED')
         ORDER BY clp.is_pinned DESC, COALESCE(l.teaching_date, DATE(clp.published_at), DATE(l.created_at)) DESC, clp.published_at DESC",
    )
    .bind(scope.staff)
    .bind(auth.user_id)
    .bind(auth.active_workspace_id)
    .bind(scope.id)
    .bind(scope.staff)
    .fetch_all(&mut *conn)
    .await?;

    #[derive(Serialize, FromRow)]
    struct PubResRow {
        public_id: String,
        title: String,
        description: Option<String>,
        topic: Option<String>,
        file_name: String,
        mime_type: String,
        file_size_bytes: u64,
        file_public_id: Option<String>,
        has_file: bool,
        can_edit: bool,
        published_at: chrono::DateTime<chrono::Utc>,
    }

    let resources = sqlx::query_as::<_, PubResRow>(
        "SELECT r.public_id, r.title, r.description, r.topic, r.file_name, r.mime_type, r.file_size_bytes,
                tf.public_id AS file_public_id,
                (tf.id IS NOT NULL OR (r.teacher_file_id IS NULL AND COALESCE(r.file_path, '') <> '')) AS has_file,
                (? AND r.owner_teacher_id = ? AND (r.workspace_id IS NULL OR r.workspace_id <=> ?)) AS can_edit,
                crp.published_at
         FROM class_resource_publications crp
         JOIN resources r ON r.id = crp.resource_id AND r.deleted_at IS NULL
         LEFT JOIN teacher_files tf ON tf.id = r.teacher_file_id AND tf.deleted_at IS NULL
         WHERE crp.class_id = ?
         ORDER BY crp.is_pinned DESC, crp.published_at DESC",
    )
    .bind(scope.staff)
    .bind(auth.user_id)
    .bind(auth.active_workspace_id)
    .bind(scope.id)
    .fetch_all(&mut *conn)
    .await?;

    Ok((
        [(CACHE_CONTROL, "private, no-store")],
        Json(ApiResponse::ok(json!({
            "lessons": lessons,
            "resources": resources
        }))),
    ))
}

#[derive(Deserialize)]
struct ChangeResource {
    title: String,
    description: Option<String>,
    topic: Option<String>,
}

async fn update_published_resource(
    State(state): State<AppState>,
    auth: AuthContext,
    Path((class, resource)): Path<(String, String)>,
    Json(payload): Json<ChangeResource>,
) -> AppResult<Json<ApiResponse<()>>> {
    auth.require_role("teacher")?;
    let title = payload.title.trim();
    if !(2..=200).contains(&title.chars().count())
        || payload
            .description
            .as_ref()
            .is_some_and(|value| value.trim().chars().count() > 1000)
        || payload
            .topic
            .as_ref()
            .is_some_and(|value| value.trim().chars().count() > 100)
    {
        return Err(AppError::Validation(
            "Kiểm tra tiêu đề, mô tả và chủ đề tài liệu.".into(),
        ));
    }
    let missing = || AppError::NotFound("Không tìm thấy tài liệu của bạn trong lớp.".into());
    if !is_valid_public_id(&resource) {
        return Err(missing());
    }
    let mut tx = state.db.begin().await?;
    let scope = material_scope(&mut tx, &auth, &class, true).await?;
    let id: u64 = sqlx::query_scalar(
        "SELECT r.id FROM resources r JOIN class_resource_publications p ON p.resource_id = r.id
         WHERE p.class_id = ? AND r.public_id = ? AND r.owner_teacher_id = ?
           AND r.deleted_at IS NULL AND (r.workspace_id IS NULL OR r.workspace_id = ?) FOR UPDATE",
    )
    .bind(scope.id)
    .bind(&resource)
    .bind(auth.user_id)
    .bind(auth.active_workspace_id)
    .fetch_optional(&mut *tx)
    .await?
    .ok_or_else(missing)?;
    sqlx::query(
        "UPDATE resources SET title = ?, description = NULLIF(?, ''), topic = NULLIF(?, ''),
                 updated_at = NOW() WHERE id = ?",
    )
    .bind(title)
    .bind(payload.description.as_deref().map(str::trim))
    .bind(payload.topic.as_deref().map(str::trim))
    .bind(id)
    .execute(&mut *tx)
    .await?;
    tx.commit().await?;
    record_audit(
        &state.db,
        Some(auth.user_id),
        "CLASS_RESOURCE_UPDATE",
        Some("class"),
        Some(scope.id),
        json!({"resource_public_id":resource}),
        None,
        None,
    )
    .await;
    Ok(Json(ApiResponse::ok(())))
}

#[derive(Deserialize)]
struct ResourceFileMode {
    preview: Option<bool>,
}

#[derive(FromRow)]
pub(super) struct ResourceFile {
    owner_id: u64,
    file_name: String,
    mime: String,
    size: u64,
    path: Option<String>,
    drive_file_id: Option<String>,
    storage_target: Option<String>,
    drive_owner_id: Option<u64>,
    drive_account_id: Option<String>,
}

impl ResourceFile {
    pub(super) async fn open(
        self,
        state: &AppState,
        mut conn: sqlx::pool::PoolConnection<sqlx::MySql>,
        headers: &HeaderMap,
        inline: bool,
    ) -> AppResult<Response> {
        if let (Some(drive_file_id), Some(storage_target)) =
            (self.drive_file_id, self.storage_target)
            && matches!(
                storage_target.as_str(),
                "system" | "teacher" | "GOOGLE_DRIVE_SYSTEM" | "GOOGLE_DRIVE_TEACHER"
            )
            && !drive_file_id.is_empty()
        {
            drop(conn);
            return StoredBinary {
                drive_file_id,
                storage_target,
                owner_id: self.drive_owner_id.unwrap_or(self.owner_id),
                drive_account_id: self.drive_account_id,
                name: self.file_name,
                mime: self.mime,
                size: self.size,
            }
            .open(state, headers, inline)
            .await;
        }
        let key = self
            .path
            .as_deref()
            .filter(|key| valid_storage_key(key))
            .ok_or_else(|| AppError::NotFound("Không tìm thấy tệp.".into()))?;
        let binary = managed_binary(
            &mut conn,
            key,
            self.owner_id,
            &self.file_name,
            &self.mime,
            self.size,
        )
        .await?;
        drop(conn);
        match binary {
            Some(binary) => binary.open(state, headers, inline).await,
            None => {
                local_binary(
                    state,
                    headers,
                    key,
                    &self.file_name,
                    &self.mime,
                    self.size,
                    inline,
                )
                .await
            }
        }
    }
}

pub(crate) async fn linked_teacher_file(
    state: &AppState,
    mut conn: sqlx::pool::PoolConnection<sqlx::MySql>,
    owner: u64,
    file: &str,
    headers: &HeaderMap,
    inline: bool,
) -> AppResult<Response> {
    let binary = sqlx::query_as::<_, ResourceFile>(
        "SELECT teacher_id AS owner_id, original_name AS file_name, mime_type AS mime, file_size AS size,
                stored_name AS path, provider_file_id AS drive_file_id, storage_target, drive_owner_id, drive_account_id
         FROM teacher_files WHERE public_id = ? AND teacher_id = ? AND deleted_at IS NULL AND UPPER(status) = 'READY'",
    ).bind(file).bind(owner).fetch_optional(&mut *conn).await?
     .ok_or_else(|| AppError::NotFound("Không tìm thấy tệp.".into()))?;
    binary.open(state, conn, headers, inline).await
}

async fn class_resource_file(
    State(state): State<AppState>,
    auth: AuthContext,
    Path((class, resource)): Path<(String, String)>,
    Query(mode): Query<ResourceFileMode>,
    headers: HeaderMap,
) -> AppResult<Response> {
    let missing = || AppError::NotFound("Không tìm thấy tệp tài liệu của lớp.".into());
    if !is_valid_public_id(&resource) {
        return Err(missing());
    }
    let mut conn = state.db.acquire().await?;
    let scope = material_scope(&mut conn, &auth, &class, false).await?;
    let file = sqlx::query_as::<_, ResourceFile>(
        "SELECT r.owner_teacher_id AS owner_id, r.file_name, r.mime_type AS mime, r.file_size_bytes AS size,
                COALESCE(tf.stored_name, r.file_path) AS path, tf.provider_file_id AS drive_file_id,
                tf.storage_target, tf.drive_owner_id, tf.drive_account_id
         FROM class_resource_publications p JOIN resources r ON r.id = p.resource_id AND r.deleted_at IS NULL
         LEFT JOIN teacher_files tf ON tf.id = r.teacher_file_id AND tf.deleted_at IS NULL
         WHERE p.class_id = ? AND r.public_id = ? AND (r.teacher_file_id IS NULL OR tf.id IS NOT NULL)",
    ).bind(scope.id).bind(&resource).fetch_optional(&mut *conn).await?.ok_or_else(missing)?;
    file.open(&state, conn, &headers, mode.preview.unwrap_or(false))
        .await
}

#[derive(Debug, Serialize, FromRow)]
pub struct TeacherFileDto {
    pub public_id: String,
    pub original_name: String,
    pub mime_type: String,
    pub file_size: u64,
    pub category: String,
    pub storage_target: String,
    pub status: String,
    pub web_view_link: Option<String>,
    pub created_at: Option<chrono::DateTime<chrono::Utc>>,
}

pub async fn list_teacher_files(
    State(state): State<AppState>,
    auth: AuthContext,
) -> AppResult<Json<ApiResponse<Vec<TeacherFileDto>>>> {
    auth.require_role("teacher")?;
    let files = sqlx::query_as::<_, TeacherFileDto>(
        "SELECT public_id, original_name, mime_type, file_size, category, storage_target, status, web_view_link, created_at
         FROM teacher_files
         WHERE teacher_id = ? AND deleted_at IS NULL
           AND (? IS NULL OR workspace_id = ? OR workspace_id IS NULL)
         ORDER BY created_at DESC LIMIT 200",
    )
    .bind(auth.user_id)
    .bind(auth.active_workspace_id)
    .bind(auth.active_workspace_id)
    .fetch_all(&state.db)
    .await?;
    Ok(Json(ApiResponse::ok(files)))
}

fn safe_extension(filename: &str) -> String {
    filename
        .rsplit('.')
        .next()
        .map(|ext| {
            ext.chars()
                .filter(|c| c.is_ascii_alphanumeric())
                .take(12)
                .collect::<String>()
                .to_ascii_lowercase()
        })
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| "bin".to_string())
}

pub async fn upload_teacher_file(
    State(state): State<AppState>,
    auth: AuthContext,
    mut multipart: Multipart,
) -> AppResult<Json<ApiResponse<TeacherFileDto>>> {
    auth.require_role("teacher")?;

    let mut file_name = String::from("upload.bin");
    let mut bytes: Option<Bytes> = None;
    let mut category = String::from("RESOURCE");

    while let Some(field) = multipart
        .next_field()
        .await
        .map_err(|e| AppError::Validation(format!("Multipart upload lỗi: {e}")))?
    {
        let field_name = field.name().unwrap_or("").to_string();
        if field_name == "category" {
            if let Ok(txt) = field.text().await {
                let clean = txt.trim();
                if !clean.is_empty() && clean.len() <= 40 {
                    category = clean.to_ascii_uppercase();
                }
            }
        } else if field_name == "file" {
            if let Some(orig) = field.file_name() {
                file_name = orig
                    .rsplit(['/', '\\'])
                    .next()
                    .unwrap_or("upload.bin")
                    .to_string();
            }
            let data = field
                .bytes()
                .await
                .map_err(|e| AppError::Validation(format!("Không đọc được tệp tải lên: {e}")))?;
            if data.len() > 50 * 1024 * 1024 {
                return Err(AppError::Validation(
                    "Kích thước tệp vượt quá giới hạn 50 MiB.".to_string(),
                ));
            }
            bytes = Some(data);
        }
    }

    let data =
        bytes.ok_or_else(|| AppError::Validation("Thiếu trường multipart `file`.".to_string()))?;
    if data.is_empty() {
        return Err(AppError::Validation("Tệp tải lên rỗng.".to_string()));
    }

    let detected_mime = validate_upload_magic_bytes(&file_name, &data).map_err(|code| {
        AppError::Validation(format!("Tệp bị từ chối bởi kiểm tra an toàn ({code})."))
    })?;

    let ext = safe_extension(&file_name);
    let public_id = new_public_id();
    let checksum = hex::encode(Sha256::digest(&data));
    let rel_path = format!("teacher_files/{}/{}.{}", auth.public_id, public_id, ext);
    let full_path = PathBuf::from(&state.config.storage_dir).join(&rel_path);

    if let Some(parent) = full_path.parent() {
        fs::create_dir_all(parent).await.map_err(|e| {
            AppError::Internal(anyhow::anyhow!("Không tạo được thư mục lưu trữ: {e}"))
        })?;
    }
    fs::write(&full_path, &data)
        .await
        .map_err(|e| AppError::Internal(anyhow::anyhow!("Không ghi được tệp: {e}")))?;

    let size_u64 = data.len() as u64;
    sqlx::query(
        "INSERT INTO teacher_files
         (public_id, teacher_id, workspace_id, provider, storage_target, provider_file_id, original_name, stored_name, extension, mime_type, file_size, category, checksum, status, created_at, updated_at)
         VALUES (?, ?, ?, 'local', 'LOCAL_MANAGED', ?, ?, ?, ?, ?, ?, ?, ?, 'READY', NOW(), NOW())",
    )
    .bind(&public_id)
    .bind(auth.user_id)
    .bind(auth.active_workspace_id)
    .bind(&rel_path)
    .bind(&file_name)
    .bind(&rel_path)
    .bind(&ext)
    .bind(detected_mime)
    .bind(size_u64)
    .bind(&category)
    .bind(&checksum)
    .execute(&state.db)
    .await?;

    let _ = sqlx::query(
        "INSERT INTO teacher_usages (user_id, active_classes_count, storage_used_bytes, created_at, updated_at)
         VALUES (?, 0, ?, NOW(), NOW())
         ON DUPLICATE KEY UPDATE storage_used_bytes = storage_used_bytes + VALUES(storage_used_bytes), updated_at = NOW()",
    )
    .bind(auth.user_id)
    .bind(size_u64)
    .execute(&state.db)
    .await;

    Ok(Json(ApiResponse::ok(TeacherFileDto {
        public_id,
        original_name: file_name,
        mime_type: detected_mime.to_string(),
        file_size: size_u64,
        category,
        storage_target: "LOCAL_MANAGED".to_string(),
        status: "READY".to_string(),
        web_view_link: None,
        created_at: Some(chrono::Utc::now()),
    })))
}

pub async fn download_file(
    State(state): State<AppState>,
    auth: AuthContext,
    Path(public_id): Path<String>,
    headers: HeaderMap,
) -> AppResult<impl IntoResponse> {
    if !is_valid_public_id(&public_id) {
        return Err(AppError::NotFound("Không tìm thấy tệp.".to_string()));
    }

    #[derive(FromRow)]
    struct FileRow {
        id: u64,
        teacher_id: u64,
        original_name: String,
        stored_name: String,
        mime_type: String,
        file_size: u64,
    }

    let row = sqlx::query_as::<_, FileRow>(
        "SELECT id, teacher_id, original_name, stored_name, mime_type, file_size
         FROM teacher_files WHERE public_id = ? AND deleted_at IS NULL LIMIT 1",
    )
    .bind(&public_id)
    .fetch_optional(&state.db)
    .await?
    .ok_or_else(|| AppError::NotFound("Không tìm thấy tệp.".to_string()))?;

    // Check access: owner teacher OR admin OR student enrolled in a class where this file is published via resources
    let mut allowed = row.teacher_id == auth.user_id || auth.is_admin();
    if !allowed {
        let count: i64 = sqlx::query_scalar(
            "SELECT COUNT(*) FROM resources r
             JOIN class_resource_publications crp ON crp.resource_id = r.id
             JOIN class_members cm ON cm.class_id = crp.class_id AND cm.user_id = ? AND cm.status = 'ACTIVE'
             WHERE r.teacher_file_id = ? AND r.deleted_at IS NULL",
        )
        .bind(auth.user_id)
        .bind(row.id)
        .fetch_one(&state.db)
        .await?;
        allowed = count > 0;
    }
    if !allowed {
        return Err(AppError::Forbidden(
            "Bạn không có quyền tải tệp này.".to_string(),
        ));
    }

    let rel = row.stored_name.trim_start_matches(['/', '\\']);
    local_binary(
        &state,
        &headers,
        rel,
        &row.original_name,
        &row.mime_type,
        row.file_size,
        true,
    )
    .await
}

pub(crate) fn valid_storage_key(key: &str) -> bool {
    !key.contains(['\\', ':', '\0']) && key.split('/').all(|part| !matches!(part, "" | "." | ".."))
}

pub(super) async fn local_binary(
    state: &AppState,
    headers: &HeaderMap,
    rel: &str,
    name: &str,
    mime: &str,
    size: u64,
    inline: bool,
) -> AppResult<Response> {
    if !valid_storage_key(rel) {
        return Err(AppError::Forbidden(
            "Đường dẫn tệp không hợp lệ.".to_string(),
        ));
    }
    let full_path = PathBuf::from(&state.config.storage_dir).join(rel);
    let mut file = fs::File::open(&full_path)
        .await
        .map_err(|_| AppError::NotFound("Không tìm thấy dữ liệu tệp trên ổ đĩa.".to_string()))?;
    let meta = file
        .metadata()
        .await
        .map_err(|e| AppError::Internal(anyhow::anyhow!("Metadata error: {e}")))?;
    let total_len = if meta.len() > 0 { meta.len() } else { size };

    let disposition = if inline && previewable(mime) {
        "inline"
    } else {
        "attachment"
    };
    let safe_filename = crate::integrations::google_auth::url_encode(name);
    let content_type_hdr = HeaderValue::from_str(mime)
        .unwrap_or_else(|_| HeaderValue::from_static("application/octet-stream"));
    let disp_hdr =
        HeaderValue::from_str(&format!("{disposition}; filename*=UTF-8''{safe_filename}"))
            .unwrap_or_else(|_| HeaderValue::from_static("attachment"));
    let mut resp_headers = HeaderMap::new();
    resp_headers.insert(CONTENT_TYPE, content_type_hdr);
    resp_headers.insert(CONTENT_DISPOSITION, disp_hdr);
    resp_headers.insert(ACCEPT_RANGES, HeaderValue::from_static("bytes"));
    resp_headers.insert(CACHE_CONTROL, HeaderValue::from_static("private, no-store"));
    resp_headers.insert(X_CONTENT_TYPE_OPTIONS, HeaderValue::from_static("nosniff"));
    resp_headers.insert(
        CONTENT_SECURITY_POLICY,
        HeaderValue::from_static("sandbox; default-src 'none'"),
    );

    if let Some(range_val) = headers.get(RANGE).and_then(|v| v.to_str().ok())
        && let Some((start, end)) = parse_http_range(range_val, total_len)
    {
        let chunk_len = end - start + 1;
        file.seek(std::io::SeekFrom::Start(start))
            .await
            .map_err(|e| AppError::Internal(anyhow::anyhow!("Seek error: {e}")))?;
        let mut buf = vec![0u8; chunk_len as usize];
        file.read_exact(&mut buf)
            .await
            .map_err(|e| AppError::Internal(anyhow::anyhow!("Read range error: {e}")))?;

        if let Ok(v) = HeaderValue::from_str(&chunk_len.to_string()) {
            resp_headers.insert(CONTENT_LENGTH, v);
        }
        if let Ok(v) = HeaderValue::from_str(&format!("bytes {start}-{end}/{total_len}")) {
            resp_headers.insert(CONTENT_RANGE, v);
        }
        return Ok((StatusCode::PARTIAL_CONTENT, resp_headers, Body::from(buf)).into_response());
    }

    let bytes = fs::read(&full_path)
        .await
        .map_err(|e| AppError::Internal(anyhow::anyhow!("Read file error: {e}")))?;
    if let Ok(v) = HeaderValue::from_str(&bytes.len().to_string()) {
        resp_headers.insert(CONTENT_LENGTH, v);
    }
    Ok((StatusCode::OK, resp_headers, Body::from(bytes)).into_response())
}

pub async fn delete_teacher_file(
    State(state): State<AppState>,
    auth: AuthContext,
    Path(public_id): Path<String>,
) -> AppResult<Json<ApiResponse<Value>>> {
    auth.require_role("teacher")?;
    if !is_valid_public_id(&public_id) {
        return Err(AppError::NotFound("Không tìm thấy tệp.".to_string()));
    }
    let affected = sqlx::query(
        "UPDATE teacher_files SET deleted_at = NOW(), updated_at = NOW()
         WHERE public_id = ? AND teacher_id = ? AND deleted_at IS NULL",
    )
    .bind(&public_id)
    .bind(auth.user_id)
    .execute(&state.db)
    .await?
    .rows_affected();

    if affected == 0 {
        return Err(AppError::NotFound(
            "Không tìm thấy tệp hoặc bạn không sở hữu tệp.".to_string(),
        ));
    }
    Ok(Json(ApiResponse::ok(json!({ "deleted": true }))))
}

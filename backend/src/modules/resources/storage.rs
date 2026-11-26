use crate::app::AppState;
use crate::error::{AppError, AppResult};
use crate::integrations::google_drive::{parse_http_range, validate_upload_magic_bytes};
use crate::modules::auth::AuthContext;
use crate::shared::{ApiResponse, is_valid_public_id, new_public_id};
use axum::Router;
use axum::body::Body;
use axum::extract::{Multipart, Path, State};
use axum::http::header::{
    ACCEPT_RANGES, CACHE_CONTROL, CONTENT_DISPOSITION, CONTENT_LENGTH, CONTENT_RANGE, CONTENT_TYPE,
    RANGE,
};
use axum::http::{HeaderMap, HeaderValue, StatusCode};
use axum::response::IntoResponse;
use axum::routing::{delete, get, post};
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
            post(publish_lesson),
        )
        .route(
            "/api/v1/classes/{class_public_id}/resources/{res_pub}/publish",
            post(publish_resource),
        )
        .route("/api/v1/files", get(list_teacher_files))
        .route("/api/v1/files/upload", post(upload_teacher_file))
        .route("/api/v1/files/{public_id}", delete(delete_teacher_file))
        .route("/api/v1/files/{public_id}/download", get(download_file))
        .route(
            "/api/v1/assignments/{publication_public_id}/submissions/upload",
            post(upload_submission_file),
        )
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
    if title.len() < 2 || title.len() > 200 {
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
                 FROM teacher_files WHERE public_id = ? AND teacher_id = ? AND deleted_at IS NULL LIMIT 1",
            )
            .bind(tf_pub)
            .bind(auth.user_id)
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
    user_id: u64,
    class_public_id: &str,
) -> AppResult<u64> {
    if !is_valid_public_id(class_public_id) {
        return Err(AppError::NotFound("Không tìm thấy lớp học.".to_string()));
    }
    sqlx::query_scalar::<_, u64>(
        "SELECT c.id FROM classes c
         LEFT JOIN class_members cm ON cm.class_id = c.id AND cm.user_id = ? AND cm.status = 'ACTIVE' AND cm.role IN ('OWNER','TEACHER','ASSISTANT')
         WHERE c.public_id = ? AND (c.owner_teacher_id = ? OR cm.id IS NOT NULL) LIMIT 1",
    )
    .bind(user_id)
    .bind(class_public_id)
    .bind(user_id)
    .fetch_optional(db)
    .await?
    .ok_or_else(|| AppError::Forbidden("Bạn không có quyền quản trị lớp học này.".to_string()))
}

pub async fn publish_lesson(
    State(state): State<AppState>,
    auth: AuthContext,
    Path((class_public_id, lesson_pub)): Path<(String, String)>,
) -> AppResult<Json<ApiResponse<Value>>> {
    auth.require_role("teacher")?;
    let class_id = ensure_class_teacher(&state.db, auth.user_id, &class_public_id).await?;
    if !is_valid_public_id(&lesson_pub) {
        return Err(AppError::NotFound("Không tìm thấy bài giảng.".to_string()));
    }
    let lesson_id: u64 = sqlx::query_scalar(
        "SELECT id FROM lessons WHERE public_id = ? AND owner_teacher_id = ? AND deleted_at IS NULL LIMIT 1",
    )
    .bind(&lesson_pub)
    .bind(auth.user_id)
    .fetch_optional(&state.db)
    .await?
    .ok_or_else(|| AppError::NotFound("Không tìm thấy bài giảng.".to_string()))?;

    sqlx::query(
        "INSERT INTO class_lesson_publications (class_id, lesson_id, published_at, is_pinned, created_at, updated_at)
         VALUES (?, ?, NOW(), 0, NOW(), NOW())
         ON DUPLICATE KEY UPDATE updated_at = NOW()",
    )
    .bind(class_id)
    .bind(lesson_id)
    .execute(&state.db)
    .await?;

    Ok(Json(ApiResponse::ok(json!({ "published": true }))))
}

pub async fn publish_resource(
    State(state): State<AppState>,
    auth: AuthContext,
    Path((class_public_id, res_pub)): Path<(String, String)>,
) -> AppResult<Json<ApiResponse<Value>>> {
    auth.require_role("teacher")?;
    let class_id = ensure_class_teacher(&state.db, auth.user_id, &class_public_id).await?;
    if !is_valid_public_id(&res_pub) {
        return Err(AppError::NotFound("Không tìm thấy tài liệu.".to_string()));
    }
    let res_id: u64 = sqlx::query_scalar(
        "SELECT id FROM resources WHERE public_id = ? AND owner_teacher_id = ? AND deleted_at IS NULL LIMIT 1",
    )
    .bind(&res_pub)
    .bind(auth.user_id)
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

pub async fn list_class_materials(
    State(state): State<AppState>,
    auth: AuthContext,
    Path(class_public_id): Path<String>,
) -> AppResult<Json<ApiResponse<Value>>> {
    if !is_valid_public_id(&class_public_id) {
        return Err(AppError::NotFound("Không tìm thấy lớp học.".to_string()));
    }
    let class_id: u64 = sqlx::query_scalar(
        "SELECT c.id FROM classes c
         LEFT JOIN class_members cm ON cm.class_id = c.id AND cm.user_id = ? AND cm.status = 'ACTIVE'
         WHERE c.public_id = ? AND (c.owner_teacher_id = ? OR cm.id IS NOT NULL) LIMIT 1",
    )
    .bind(auth.user_id)
    .bind(&class_public_id)
    .bind(auth.user_id)
    .fetch_optional(&state.db)
    .await?
    .ok_or_else(|| AppError::Forbidden("Bạn không thuộc lớp học này.".to_string()))?;

    #[derive(Serialize, FromRow)]
    struct PubLessonRow {
        public_id: String,
        title: String,
        #[sqlx(rename = "type")]
        lesson_type: String,
        description: Option<String>,
        topic: Option<String>,
        published_at: chrono::DateTime<chrono::Utc>,
    }

    let lessons = sqlx::query_as::<_, PubLessonRow>(
        "SELECT l.public_id, l.title, l.type, l.description, l.topic, clp.published_at
         FROM class_lesson_publications clp
         JOIN lessons l ON l.id = clp.lesson_id AND l.deleted_at IS NULL
         WHERE clp.class_id = ?
         ORDER BY clp.is_pinned DESC, clp.published_at DESC",
    )
    .bind(class_id)
    .fetch_all(&state.db)
    .await?;

    #[derive(Serialize, FromRow)]
    struct PubResRow {
        public_id: String,
        title: String,
        description: Option<String>,
        file_name: String,
        mime_type: String,
        file_size_bytes: u64,
        file_public_id: Option<String>,
        published_at: chrono::DateTime<chrono::Utc>,
    }

    let resources = sqlx::query_as::<_, PubResRow>(
        "SELECT r.public_id, r.title, r.description, r.file_name, r.mime_type, r.file_size_bytes,
                tf.public_id AS file_public_id, crp.published_at
         FROM class_resource_publications crp
         JOIN resources r ON r.id = crp.resource_id AND r.deleted_at IS NULL
         LEFT JOIN teacher_files tf ON tf.id = r.teacher_file_id
         WHERE crp.class_id = ?
         ORDER BY crp.is_pinned DESC, crp.published_at DESC",
    )
    .bind(class_id)
    .fetch_all(&state.db)
    .await?;

    Ok(Json(ApiResponse::ok(json!({
        "lessons": lessons,
        "resources": resources
    }))))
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
    if rel.contains("..") {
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
    let total_len = if meta.len() > 0 {
        meta.len()
    } else {
        row.file_size
    };

    let safe_filename = row.original_name.replace(['"', '\\', '\r', '\n'], "_");
    let content_type_hdr = HeaderValue::from_str(&row.mime_type)
        .unwrap_or_else(|_| HeaderValue::from_static("application/octet-stream"));
    let disp_hdr = HeaderValue::from_str(&format!("inline; filename=\"{safe_filename}\""))
        .unwrap_or_else(|_| HeaderValue::from_static("inline"));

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

        let mut resp_headers = HeaderMap::new();
        resp_headers.insert(CONTENT_TYPE, content_type_hdr);
        resp_headers.insert(CONTENT_DISPOSITION, disp_hdr);
        resp_headers.insert(ACCEPT_RANGES, HeaderValue::from_static("bytes"));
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
    let mut resp_headers = HeaderMap::new();
    resp_headers.insert(CONTENT_TYPE, content_type_hdr);
    resp_headers.insert(CONTENT_DISPOSITION, disp_hdr);
    resp_headers.insert(ACCEPT_RANGES, HeaderValue::from_static("bytes"));
    resp_headers.insert(
        CACHE_CONTROL,
        HeaderValue::from_static("private, max-age=300"),
    );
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

pub async fn upload_submission_file(
    State(state): State<AppState>,
    auth: AuthContext,
    Path(publication_public_id): Path<String>,
    mut multipart: Multipart,
) -> AppResult<Json<ApiResponse<Value>>> {
    auth.require_role("student")?;
    if !is_valid_public_id(&publication_public_id) {
        return Err(AppError::NotFound("Không tìm thấy bài tập.".to_string()));
    }

    #[derive(FromRow)]
    struct PubRow {
        id: u64,
        assignment_scope: Option<String>,
    }
    let pub_row = sqlx::query_as::<_, PubRow>(
        "SELECT ap.id, ap.assignment_scope
         FROM assignment_publications ap
         JOIN class_members cm ON cm.class_id = ap.class_id AND cm.user_id = ? AND cm.role = 'STUDENT' AND cm.status = 'ACTIVE'
         WHERE ap.public_id = ? AND ap.status = 'PUBLISHED' LIMIT 1",
    )
    .bind(auth.user_id)
    .bind(&publication_public_id)
    .fetch_optional(&state.db)
    .await?
    .ok_or_else(|| AppError::Forbidden("Bạn không có quyền nộp tệp cho bài tập này.".to_string()))?;

    if pub_row.assignment_scope.as_deref() == Some("selected") {
        let assigned: i64 = sqlx::query_scalar(
            "SELECT COUNT(*) FROM assignment_publication_students WHERE assignment_publication_id = ? AND student_id = ?",
        )
        .bind(pub_row.id)
        .bind(auth.user_id)
        .fetch_one(&state.db)
        .await?;
        if assigned == 0 {
            return Err(AppError::Forbidden(
                "Bài tập này không giao cho bạn.".to_string(),
            ));
        }
    }

    let mut orig_name = String::from("submission.bin");
    let mut file_bytes: Option<Bytes> = None;
    while let Some(field) = multipart
        .next_field()
        .await
        .map_err(|e| AppError::Validation(format!("Multipart error: {e}")))?
    {
        if field.name() == Some("file") {
            if let Some(n) = field.file_name() {
                orig_name = n
                    .rsplit(['/', '\\'])
                    .next()
                    .unwrap_or("submission.bin")
                    .to_string();
            }
            let data = field
                .bytes()
                .await
                .map_err(|e| AppError::Validation(format!("Read error: {e}")))?;
            if data.len() > 25 * 1024 * 1024 {
                return Err(AppError::Validation(
                    "Tệp bài nộp vượt quá 25 MiB.".to_string(),
                ));
            }
            file_bytes = Some(data);
        }
    }
    let data =
        file_bytes.ok_or_else(|| AppError::Validation("Thiếu trường `file`.".to_string()))?;
    let mime = validate_upload_magic_bytes(&orig_name, &data)
        .map_err(|c| AppError::Validation(format!("Tệp bị từ chối ({c}).")))?;

    let mut tx = state.db.begin().await?;
    let sub_id: u64 = match sqlx::query_scalar::<_, u64>(
        "SELECT id FROM submissions WHERE assignment_publication_id = ? AND student_id = ? AND deleted_at IS NULL LIMIT 1",
    )
    .bind(pub_row.id)
    .bind(auth.user_id)
    .fetch_optional(&mut *tx)
    .await?
    {
        Some(id) => id,
        None => {
            let sub_pub = new_public_id();
            sqlx::query(
                "INSERT INTO submissions (public_id, assignment_publication_id, student_id, status, submitted_at, created_at, updated_at)
                 VALUES (?, ?, ?, 'SUBMITTED', NOW(), NOW(), NOW())",
            )
            .bind(&sub_pub)
            .bind(pub_row.id)
            .bind(auth.user_id)
            .execute(&mut *tx)
            .await?
            .last_insert_id()
        }
    };

    let sf_pub = new_public_id();
    let ext = safe_extension(&orig_name);
    let storage_key = format!("submissions/{sub_id}/{sf_pub}.{ext}");
    let full_path = PathBuf::from(&state.config.storage_dir).join(&storage_key);
    if let Some(parent) = full_path.parent() {
        fs::create_dir_all(parent)
            .await
            .map_err(|e| AppError::Internal(anyhow::anyhow!("Storage dir error: {e}")))?;
    }
    fs::write(&full_path, &data)
        .await
        .map_err(|e| AppError::Internal(anyhow::anyhow!("Storage write error: {e}")))?;

    sqlx::query(
        "INSERT INTO submission_files (public_id, submission_id, version, request_key, original_filename, storage_key, mime_type, file_size, is_late, created_at, updated_at)
         VALUES (?, ?, 1, ?, ?, ?, ?, ?, 0, NOW(), NOW())",
    )
    .bind(&sf_pub)
    .bind(sub_id)
    .bind(&sf_pub)
    .bind(&orig_name)
    .bind(&storage_key)
    .bind(mime)
    .bind(data.len() as u32)
    .execute(&mut *tx)
    .await?;

    tx.commit().await?;

    Ok(Json(ApiResponse::ok(json!({
        "file_public_id": sf_pub,
        "original_filename": orig_name,
        "mime_type": mime,
        "file_size": data.len()
    }))))
}

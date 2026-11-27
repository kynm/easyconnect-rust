use super::{file_validation, submission};
use crate::app::AppState;
use crate::error::{AppError, AppResult};
use crate::integrations::google_auth::url_encode;
use crate::modules::auth::AuthContext;
use crate::shared::{ApiResponse, is_valid_public_id, new_public_id};
use axum::Json;
use axum::body::{Body, Bytes};
use axum::extract::{Multipart, Path, State};
use axum::http::{HeaderMap, HeaderValue, Request, header};
use axum::response::IntoResponse;
use chrono::Utc;
use serde::Serialize;
use serde_json::{Value, json};
use sqlx::FromRow;
use std::path::{Path as FsPath, PathBuf};
use tokio::fs;
use tower::ServiceExt;
use tower_http::services::ServeFile;
use uuid::Uuid;

#[derive(FromRow, Serialize)]
struct FileDto {
    public_id: String,
    original_filename: String,
    mime_type: String,
    file_size: u32,
    version: u32,
}

pub(super) struct IncomingFile {
    pub name: String,
    pub mime: &'static str,
    pub extension: String,
    pub data: Bytes,
}

pub(super) async fn read_file(
    field: axum::extract::multipart::Field<'_>,
) -> AppResult<IncomingFile> {
    let name = field
        .file_name()
        .ok_or_else(|| AppError::Validation("Thiếu tên tệp.".into()))?
        .to_owned();
    let data = field
        .bytes()
        .await
        .map_err(|_| AppError::Validation("Không thể đọc tệp.".into()))?;
    if data.is_empty() || data.len() > 20 * file_validation::MIB {
        return Err(AppError::Validation(
            "Tệp phải có dữ liệu và không vượt quá 20 MiB.".into(),
        ));
    }
    tokio::task::spawn_blocking(move || {
        let (mime, extension) = file_validation::validate(&name, &data)?;
        Ok(IncomingFile {
            name,
            mime,
            extension,
            data,
        })
    })
    .await
    .map_err(|error| AppError::Internal(error.into()))?
}

pub(super) fn check_essay_files(files: &[IncomingFile]) -> AppResult<()> {
    if files.len() > 5
        || files.iter().any(|file| {
            !matches!(
                file.extension.as_str(),
                "pdf" | "docx" | "jpg" | "jpeg" | "png"
            )
        })
    {
        return Err(AppError::Validation(
            "Bài tự luận nhận tối đa 5 tệp PDF, DOCX, JPG hoặc PNG.".into(),
        ));
    }
    Ok(())
}

pub(super) async fn scan_files(state: &AppState, files: &[IncomingFile]) -> AppResult<()> {
    if let Some(scanner) = state.config.upload_clamav_addr.as_deref() {
        for file in files {
            file_validation::scan_clamav(scanner, &file.data).await?;
        }
    }
    Ok(())
}

#[derive(Default)]
pub(super) struct PendingFiles {
    paths: Vec<PathBuf>,
}

impl PendingFiles {
    pub async fn write(&mut self, root: &str, key: &str, data: &[u8]) -> AppResult<()> {
        let path = FsPath::new(root).join(key);
        let parent = path
            .parent()
            .ok_or_else(|| AppError::Internal(anyhow::anyhow!("Missing upload directory")))?;
        fs::create_dir_all(parent)
            .await
            .map_err(|err| AppError::Internal(err.into()))?;
        self.paths.push(path.clone());
        fs::write(path, data)
            .await
            .map_err(|err| AppError::Internal(err.into()))?;
        Ok(())
    }

    pub fn retain_on_commit(&mut self) {
        // A lost commit acknowledgement cannot distinguish rollback from a committed row.
        self.paths.clear();
    }
}

impl Drop for PendingFiles {
    fn drop(&mut self) {
        for path in &self.paths {
            let _ = std::fs::remove_file(path);
        }
    }
}

pub(super) async fn upload(
    State(state): State<AppState>,
    auth: AuthContext,
    Path(publication_public_id): Path<String>,
    mut multipart: Multipart,
) -> AppResult<Json<ApiResponse<Value>>> {
    auth.require_role("student")?;
    if !is_valid_public_id(&publication_public_id) {
        return Err(AppError::NotFound("Không tìm thấy bài tập.".into()));
    }
    let mut files = Vec::new();
    let mut request_key = None;
    let mut content = None;
    while let Some(field) = multipart
        .next_field()
        .await
        .map_err(|_| AppError::Validation("Dữ liệu nộp bài không hợp lệ.".into()))?
    {
        match field.name() {
            Some("file" | "files[]" | "files") if files.len() < 10 => {
                files.push(read_file(field).await?)
            }
            Some("request_key") if request_key.is_none() => {
                let key = field
                    .text()
                    .await
                    .map_err(|_| AppError::Validation("Mã yêu cầu không hợp lệ.".into()))?;
                request_key = Some(
                    Uuid::parse_str(&key)
                        .map_err(|_| AppError::Validation("Mã yêu cầu phải là UUID.".into()))?
                        .to_string(),
                );
            }
            Some("content") if content.is_none() => {
                let text = field
                    .text()
                    .await
                    .map_err(|_| AppError::Validation("Nội dung không hợp lệ.".into()))?;
                if text.chars().count() > 50_000 {
                    return Err(AppError::Validation("Nội dung bài làm quá dài.".into()));
                }
                content = Some(text.trim().to_owned());
            }
            _ => {
                return Err(AppError::Validation(
                    "Trường nộp bài không hợp lệ hoặc vượt giới hạn 10 tệp.".into(),
                ));
            }
        }
    }
    let request_key =
        request_key.ok_or_else(|| AppError::Validation("Thiếu mã yêu cầu nộp bài.".into()))?;
    if files.is_empty() {
        return Err(AppError::Validation(
            "Vui lòng chọn ít nhất một tệp.".into(),
        ));
    }

    let received_at = Utc::now();
    scan_files(&state, &files).await?;
    let mut tx = state.db.begin().await?;
    let publication =
        submission::lock_publication(&mut tx, &publication_public_id, auth.user_id).await?;
    if !publication.accepts_files() {
        return Err(AppError::Validation("Bài tập này chỉ nhận văn bản.".into()));
    }
    let previous = submission::lock_existing(&mut tx, publication.id, auth.user_id).await?;
    if let Some(previous) = &previous {
        let retried = sqlx::query_as::<_, FileDto>(
            "SELECT public_id, original_filename, mime_type, file_size, version FROM submission_files
             WHERE submission_id = ? AND (request_key = ? OR request_key LIKE CONCAT(?, ':%'))
             ORDER BY version",
        )
        .bind(previous.id)
        .bind(&request_key)
        .bind(&request_key)
        .fetch_all(&mut *tx)
        .await?;
        if !retried.is_empty() {
            return Ok(file_response(
                previous.public_id.clone(),
                &previous.status,
                &retried,
            ));
        }
    }
    let status = publication.status_when_submitted(received_at)?;
    publication.require_resubmission_allowed(previous.as_ref())?;
    let is_essay = publication.assignment_type == "ESSAY";
    if is_essay {
        check_essay_files(&files)?;
    } else if files
        .iter()
        .any(|file| file.extension != "pdf" && file.data.len() > 5 * file_validation::MIB)
    {
        return Err(AppError::Validation(
            "Mỗi tệp bài tập phải nhỏ hơn hoặc bằng 5 MiB, trừ PDF.".into(),
        ));
    }
    if !publication.accepts_text() && content.as_deref().is_some_and(|value| !value.is_empty()) {
        return Err(AppError::Validation("Bài tập này chỉ nhận tệp.".into()));
    }
    let content = if publication.accepts_text() {
        content
            .as_deref()
            .or_else(|| previous.as_ref().and_then(|row| row.content.as_deref()))
            .unwrap_or_default()
    } else {
        ""
    };
    let (submission_id, submission_pub) = submission::save(
        &mut tx,
        publication.id,
        auth.user_id,
        previous.as_ref(),
        content,
        status,
        received_at,
    )
    .await?;
    if is_essay && previous.is_some() {
        sqlx::query("UPDATE submission_files SET archived_at = NOW() WHERE submission_id = ? AND archived_at IS NULL")
            .bind(submission_id).execute(&mut *tx).await?;
    }
    let latest_version: i64 = sqlx::query_scalar(
        "SELECT COALESCE(MAX(version), 0) FROM submission_files WHERE submission_id = ?",
    )
    .bind(submission_id)
    .fetch_one(&mut *tx)
    .await?;
    let mut version =
        u32::try_from(latest_version).map_err(|error| AppError::Internal(error.into()))?;
    let mut pending = PendingFiles::default();
    let mut saved = Vec::with_capacity(files.len());
    for (index, file) in files.into_iter().enumerate() {
        version = version
            .checked_add(1)
            .ok_or_else(|| AppError::Conflict("Đã hết số phiên bản tệp.".into()))?;
        let public_id = new_public_id();
        let key = format!("submissions/{public_id}.{}", file.extension);
        pending
            .write(&state.config.storage_dir, &key, &file.data)
            .await?;
        let file_size = file.data.len() as u32;
        sqlx::query(
            "INSERT INTO submission_files (public_id, submission_id, version, request_key, original_filename,
                 storage_key, mime_type, file_size, is_late, created_at, updated_at)
             VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, NOW(), NOW())",
        )
        .bind(&public_id).bind(submission_id).bind(version).bind(format!("{request_key}:{index}"))
        .bind(&file.name).bind(key).bind(file.mime).bind(file_size).bind(status == "LATE")
        .execute(&mut *tx).await?;
        saved.push(FileDto {
            public_id,
            original_filename: file.name,
            mime_type: file.mime.to_owned(),
            file_size,
            version,
        });
    }
    pending.retain_on_commit();
    tx.commit().await?;
    Ok(file_response(submission_pub, status, &saved))
}

fn file_response(
    submission_pub: String,
    status: &str,
    files: &[FileDto],
) -> Json<ApiResponse<Value>> {
    let first = files.first();
    Json(ApiResponse::ok(json!({
        "public_id": submission_pub,
        "status": status,
        "files": files,
        "file_public_id": first.map(|file| &file.public_id),
        "original_filename": first.map(|file| &file.original_filename),
        "mime_type": first.map(|file| &file.mime_type),
        "file_size": first.map(|file| file.file_size)
    })))
}

pub(super) async fn download(
    State(state): State<AppState>,
    auth: AuthContext,
    Path(public_id): Path<String>,
    headers: HeaderMap,
) -> AppResult<impl IntoResponse> {
    if !is_valid_public_id(&public_id) {
        return Err(missing());
    }
    let student = auth.require_role("student").is_ok();
    let teacher = auth.require_role("teacher").is_ok();
    let (key, filename): (String, String) = sqlx::query_as(
        "SELECT sf.storage_key, sf.original_filename FROM submission_files sf
         JOIN submissions s ON s.id = sf.submission_id AND s.deleted_at IS NULL
         JOIN assignment_publications ap ON ap.id = s.assignment_publication_id
         JOIN classes c ON c.id = ap.class_id
         WHERE sf.public_id = ? AND sf.archived_at IS NULL
           AND ((? AND s.student_id = ? AND ap.status IN ('PUBLISHED','CLOSED')
                 AND EXISTS (SELECT 1 FROM class_members cm WHERE cm.class_id = c.id AND cm.user_id = s.student_id
                     AND cm.status = 'ACTIVE' AND cm.role = 'STUDENT')
                 AND (ap.assignment_scope IS NULL OR ap.assignment_scope = 'all'
                   OR EXISTS (SELECT 1 FROM assignment_publication_students aps
                              WHERE aps.assignment_publication_id = ap.id AND aps.student_id = s.student_id)))
                OR (? AND (c.workspace_id IS NULL OR c.workspace_id = ?)
                  AND (c.owner_teacher_id = ? OR EXISTS (SELECT 1 FROM class_members cm
                       WHERE cm.class_id = c.id AND cm.user_id = ? AND cm.status = 'ACTIVE'
                         AND cm.role IN ('OWNER','TEACHER','ASSISTANT')))))",
    )
    .bind(&public_id).bind(student).bind(auth.user_id).bind(teacher).bind(auth.active_workspace_id)
    .bind(auth.user_id).bind(auth.user_id).fetch_optional(&state.db).await?.ok_or_else(missing)?;
    serve_private(
        &state.config.storage_dir,
        "submissions",
        &key,
        &filename,
        headers,
    )
    .await
}

fn missing() -> AppError {
    AppError::NotFound("Không tìm thấy tệp hoặc bạn không có quyền truy cập.".into())
}

pub(super) async fn serve_private(
    root: &str,
    prefix: &str,
    key: &str,
    filename: &str,
    headers: HeaderMap,
) -> AppResult<axum::response::Response> {
    let rel = FsPath::new(key);
    if !rel.starts_with(prefix)
        || rel
            .components()
            .any(|part| !matches!(part, std::path::Component::Normal(_)))
    {
        return Err(missing());
    }
    let root = fs::canonicalize(root).await.map_err(|_| missing())?;
    let path = fs::canonicalize(root.join(rel))
        .await
        .map_err(|_| missing())?;
    if !path.starts_with(root.join(prefix)) {
        return Err(missing());
    }
    let mut request = Request::new(Body::empty());
    if let Some(value) = headers.get(header::RANGE) {
        request.headers_mut().insert(header::RANGE, value.clone());
    }
    let mut response = match ServeFile::new(path).oneshot(request).await {
        Ok(response) => response.into_response(),
        Err(never) => match never {},
    };
    let safe_name = url_encode(filename);
    let disposition = HeaderValue::from_str(&format!("attachment; filename*=UTF-8''{safe_name}"))
        .unwrap_or_else(|_| HeaderValue::from_static("attachment"));
    response
        .headers_mut()
        .insert(header::CONTENT_DISPOSITION, disposition);
    response.headers_mut().insert(
        header::CONTENT_TYPE,
        HeaderValue::from_static("application/octet-stream"),
    );
    response.headers_mut().insert(
        header::CACHE_CONTROL,
        HeaderValue::from_static("private, no-store"),
    );
    response.headers_mut().insert(
        header::X_CONTENT_TYPE_OPTIONS,
        HeaderValue::from_static("nosniff"),
    );
    Ok(response)
}

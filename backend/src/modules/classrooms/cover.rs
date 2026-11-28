use crate::app::AppState;
use crate::error::{AppError, AppResult};
use crate::integrations::google_drive::objects::managed_binary_on_disk;
use crate::modules::auth::AuthContext;
use crate::security::audit::record_audit;
use crate::shared::{ApiResponse, is_valid_public_id, new_public_id};
use axum::extract::{DefaultBodyLimit, Multipart, Path, State};
use axum::http::{HeaderMap, header};
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
use axum::{Json, Router};
use image::{ImageFormat, ImageReader, Limits, imageops::FilterType};
use serde_json::json;
use sqlx::{FromRow, MySqlConnection};
use std::{io::Cursor, path::PathBuf};

const MAX_BYTES: usize = 5 * 1024 * 1024;

pub(super) fn router() -> Router<AppState> {
    Router::new()
        .route("/api/v1/classes/{class}/cover", get(show).delete(remove))
        .route(
            "/api/v1/classes/{class}/cover",
            post(upload).layer(DefaultBodyLimit::max(MAX_BYTES + 64 * 1024)),
        )
}

#[derive(FromRow)]
struct ClassCover {
    id: u64,
    owner_teacher_id: u64,
    cover_image: Option<String>,
}

async fn scope(
    conn: &mut MySqlConnection,
    auth: &AuthContext,
    class: &str,
    write: bool,
) -> AppResult<ClassCover> {
    let missing = || AppError::NotFound("Không tìm thấy ảnh bìa lớp.".into());
    if !is_valid_public_id(class) {
        return Err(missing());
    }
    let teacher = auth.require_role("teacher").is_ok();
    if write {
        auth.require_role("teacher")?;
    } else if !teacher {
        auth.require_role("student")?;
    }
    let lock = if write { " FOR UPDATE" } else { "" };
    let query = format!(
        "SELECT c.id, c.owner_teacher_id, c.cover_image FROM classes c
         LEFT JOIN class_members m ON m.class_id = c.id AND m.user_id = ? AND m.status = 'ACTIVE'
         WHERE c.public_id = ?
           AND ((? AND (c.workspace_id IS NULL OR c.workspace_id = ?)
                 AND (c.owner_teacher_id = ? OR m.role IN ('OWNER','TEACHER','ASSISTANT')))
                OR (NOT ? AND m.role = 'STUDENT')) LIMIT 1{lock}"
    );
    sqlx::query_as(&query)
        .bind(auth.user_id)
        .bind(class)
        .bind(teacher)
        .bind(auth.active_workspace_id)
        .bind(auth.user_id)
        .bind(teacher)
        .fetch_optional(conn)
        .await?
        .ok_or_else(missing)
}

fn mime(format: ImageFormat) -> Option<&'static str> {
    match format {
        ImageFormat::Jpeg => Some("image/jpeg"),
        ImageFormat::Png => Some("image/png"),
        ImageFormat::WebP => Some("image/webp"),
        _ => None,
    }
}

fn reencode(bytes: &[u8]) -> AppResult<Vec<u8>> {
    let invalid =
        || AppError::Validation("Ảnh bìa cần là JPEG, PNG hoặc WebP, tối đa 5 MiB.".into());
    let format = image::guess_format(bytes)
        .ok()
        .filter(|format| mime(*format).is_some())
        .ok_or_else(invalid)?;
    let reader = || ImageReader::with_format(Cursor::new(bytes), format);
    let (width, height) = reader().into_dimensions().map_err(|_| invalid())?;
    if width == 0
        || height == 0
        || width > 8192
        || height > 8192
        || u64::from(width) * u64::from(height) > 16_000_000
    {
        return Err(invalid());
    }
    let mut reader = reader();
    let mut limits = Limits::default();
    limits.max_image_width = Some(8192);
    limits.max_image_height = Some(8192);
    limits.max_alloc = Some(128 * 1024 * 1024);
    reader.limits(limits);
    let image = reader
        .decode()
        .map_err(|_| invalid())?
        .resize_to_fill(1200, 320, FilterType::Triangle)
        .to_rgb8();
    let mut output = Vec::new();
    image::codecs::jpeg::JpegEncoder::new_with_quality(&mut output, 88)
        .encode_image(&image)
        .map_err(|error| AppError::Internal(error.into()))?;
    Ok(output)
}

fn local_path(state: &AppState, key: &str) -> PathBuf {
    PathBuf::from(&state.config.storage_dir).join(key)
}

fn own_key(class: &str, key: &str) -> bool {
    key.strip_prefix(&format!("class_banners/{class}/"))
        .and_then(|file| file.strip_suffix(".jpg"))
        .is_some_and(is_valid_public_id)
}

async fn show(
    State(state): State<AppState>,
    auth: AuthContext,
    Path(class): Path<String>,
    headers: HeaderMap,
) -> AppResult<Response> {
    let mut conn = state.db.acquire().await?;
    let row = scope(&mut conn, &auth, &class, false).await?;
    let missing = || AppError::NotFound("Không tìm thấy ảnh bìa lớp.".into());
    let key = row
        .cover_image
        .as_deref()
        .filter(|key| {
            key.strip_prefix("class_banners/").is_some_and(|value| {
                !value.contains(['\\', ':', '\0'])
                    && value
                        .split('/')
                        .all(|part| !matches!(part, "" | "." | ".."))
            })
        })
        .ok_or_else(missing)?;
    if !own_key(&class, key)
        && let Some(file) = managed_binary_on_disk(
            &mut conn,
            "public",
            key,
            row.owner_teacher_id,
            "anh-bia-lop",
            "image/jpeg",
            0,
        )
        .await?
    {
        drop(conn);
        if !matches!(
            file.mime.as_str(),
            "image/jpeg" | "image/png" | "image/webp"
        ) {
            return Err(missing());
        }
        return file.open(&state, &headers, true).await;
    }
    drop(conn);
    let bytes = tokio::fs::read(local_path(&state, key))
        .await
        .map_err(|_| missing())?;
    let content_type = image::guess_format(&bytes)
        .ok()
        .and_then(mime)
        .ok_or_else(missing)?;
    Ok((
        [
            (header::CONTENT_TYPE, content_type),
            (header::CACHE_CONTROL, "private, no-store"),
            (header::X_CONTENT_TYPE_OPTIONS, "nosniff"),
        ],
        bytes,
    )
        .into_response())
}

async fn upload(
    State(state): State<AppState>,
    auth: AuthContext,
    Path(class): Path<String>,
    mut form: Multipart,
) -> AppResult<Json<ApiResponse<()>>> {
    auth.require_role("teacher")?;
    {
        let mut conn = state.db.acquire().await?;
        let _ = scope(&mut conn, &auth, &class, false).await?;
    }
    let invalid = || AppError::Validation("Chọn một ảnh bìa không vượt 5 MiB.".into());
    let field = form
        .next_field()
        .await
        .map_err(|_| invalid())?
        .filter(|field| field.name() == Some("file"))
        .ok_or_else(invalid)?;
    let data = field.bytes().await.map_err(|_| invalid())?;
    if data.is_empty()
        || data.len() > MAX_BYTES
        || form.next_field().await.map_err(|_| invalid())?.is_some()
    {
        return Err(invalid());
    }
    let bytes = tokio::task::spawn_blocking(move || reencode(&data))
        .await
        .map_err(|error| AppError::Internal(error.into()))??;
    let key = format!("class_banners/{class}/{}.jpg", new_public_id());
    let path = local_path(&state, &key);
    if let Some(parent) = path.parent() {
        tokio::fs::create_dir_all(parent)
            .await
            .map_err(|error| AppError::Internal(error.into()))?;
    }
    tokio::fs::write(&path, bytes)
        .await
        .map_err(|error| AppError::Internal(error.into()))?;
    if let Err(error) = replace(&state, &auth, &class, Some(&key)).await {
        let _ = tokio::fs::remove_file(path).await;
        return Err(error);
    }
    Ok(Json(ApiResponse::ok(())))
}

async fn remove(
    State(state): State<AppState>,
    auth: AuthContext,
    Path(class): Path<String>,
) -> AppResult<Json<ApiResponse<()>>> {
    replace(&state, &auth, &class, None).await?;
    Ok(Json(ApiResponse::ok(())))
}

async fn replace(
    state: &AppState,
    auth: &AuthContext,
    class: &str,
    new: Option<&str>,
) -> AppResult<()> {
    let mut tx = state.db.begin().await?;
    let row = scope(&mut tx, auth, class, true).await?;
    sqlx::query("UPDATE classes SET cover_image = ?, updated_at = NOW() WHERE id = ?")
        .bind(new)
        .bind(row.id)
        .execute(&mut *tx)
        .await?;
    tx.commit().await?;
    if let Some(previous) = row.cover_image.filter(|key| own_key(class, key)) {
        let _ = tokio::fs::remove_file(local_path(state, &previous)).await;
    }
    record_audit(
        &state.db,
        Some(auth.user_id),
        "CLASS_COVER_UPDATE",
        Some("class"),
        Some(row.id),
        json!({"has_cover":new.is_some()}),
        None,
        None,
    )
    .await;
    Ok(())
}

use super::{AttachmentDto, PostDto, access, find_post, require_posting};
use crate::app::AppState;
use crate::error::{AppError, AppResult};
use crate::integrations::google_drive::{
    objects::{StorageSession, StoredBinary},
    validate_upload_magic_bytes,
};
use crate::modules::assignments::file_validation::scan_clamav;
use crate::modules::auth::AuthContext;
use crate::security::audit::record_audit;
use crate::shared::{ApiResponse, new_public_id};
use axum::Json;
use axum::body::Bytes;
use axum::extract::Multipart;
use serde_json::json;
use sha2::{Digest, Sha256};
use sqlx::FromRow;
use tokio::fs::File;
use tokio::io::{AsyncReadExt, AsyncSeekExt, AsyncWriteExt};

const FILE_MAX: usize = 50 * 1024 * 1024;
const COUNT_MAX: usize = 5;
pub(crate) const REQUEST_MAX: usize = COUNT_MAX * FILE_MAX + 1024 * 1024;

pub(super) async fn cleanup_deleted_post(
    state: &AppState,
    class: u64,
    post: &str,
) -> AppResult<()> {
    #[derive(FromRow)]
    struct DeletedAttachment {
        attachment_id: u64,
        #[sqlx(flatten)]
        binary: StoredBinary,
    }
    let files = sqlx::query_as::<_, DeletedAttachment>(
        "SELECT a.id AS attachment_id, a.drive_file_id, COALESCE(a.storage_target, 'system') AS storage_target,
                COALESCE(a.drive_owner_id, c.owner_teacher_id) AS owner_id, a.drive_account_id,
                a.original_filename AS name, a.mime_type AS mime, a.file_size AS size
         FROM class_post_attachments a JOIN class_posts p ON p.id = a.post_id AND p.class_id = a.class_id
         JOIN classes c ON c.id = p.class_id
         WHERE p.class_id = ? AND p.public_id = ? AND p.deleted_at IS NOT NULL AND a.comment_id IS NULL
           AND EXISTS (SELECT 1 FROM drive_objects o WHERE o.drive_file_id = a.drive_file_id
                        AND o.owner_type = 'class' AND o.owner_id = p.class_id
                        AND o.business_type = 'class_post' AND o.status = 'ready')
           AND NOT EXISTS (SELECT 1 FROM class_post_attachments a2 JOIN class_posts p2 ON p2.id = a2.post_id
                           WHERE a2.drive_file_id = a.drive_file_id AND p2.deleted_at IS NULL)",
    ).bind(class).bind(post).fetch_all(&state.db).await?;
    let mut deferred = false;
    for file in files {
        let binary = file.binary;
        let storage = StorageSession::stored(
            state,
            &binary.storage_target,
            binary.owner_id,
            binary.drive_account_id.as_deref(),
        )
        .await;
        let Ok(storage) = storage else {
            deferred = true;
            continue;
        };
        if storage.delete(&binary.drive_file_id).await.is_err() {
            deferred = true;
            continue;
        }
        let mut tx = state.db.begin().await?;
        sqlx::query("UPDATE drive_objects SET status = 'deleted', updated_at = NOW()
                     WHERE drive_file_id = ? AND owner_id = ? AND owner_type = 'class' AND business_type = 'class_post'")
            .bind(&binary.drive_file_id).bind(class).execute(&mut *tx).await?;
        sqlx::query("DELETE FROM class_post_attachments WHERE id = ?")
            .bind(file.attachment_id)
            .execute(&mut *tx)
            .await?;
        tx.commit().await?;
    }
    if deferred {
        return Err(AppError::ServiceUnavailable(
            "Còn tệp Drive cần dọn.".into(),
        ));
    }
    Ok(())
}

struct Incoming {
    name: String,
    temp: File,
}

pub(super) fn invalid_form() -> AppError {
    AppError::Validation(
        "Kiểm tra nội dung và tệp đính kèm. Mỗi bài có tối đa 5 tệp, 50 MiB mỗi tệp.".into(),
    )
}

async fn read_form(mut form: Multipart) -> AppResult<(String, Vec<Incoming>)> {
    let mut content = None;
    let mut files = Vec::new();
    while let Some(mut field) = form.next_field().await.map_err(|_| invalid_form())? {
        if field.name() == Some("content") && field.file_name().is_none() && content.is_none() {
            let mut value = Vec::new();
            while let Some(chunk) = field.chunk().await.map_err(|_| invalid_form())? {
                if value.len() + chunk.len() > 12_000 {
                    return Err(invalid_form());
                }
                value.extend_from_slice(&chunk);
            }
            content = Some(String::from_utf8(value).map_err(|_| invalid_form())?);
            continue;
        }
        if !matches!(field.name(), Some("attachments" | "attachments[]"))
            || files.len() >= COUNT_MAX
        {
            return Err(invalid_form());
        }
        let name = field
            .file_name()
            .map(str::trim)
            .filter(|value| {
                !value.is_empty()
                    && value.chars().count() <= 255
                    && !value.contains(['/', '\\'])
                    && !value.chars().any(char::is_control)
            })
            .ok_or_else(invalid_form)?
            .to_owned();
        let handle = tokio::task::spawn_blocking(tempfile::tempfile)
            .await
            .map_err(|error| AppError::Internal(error.into()))?
            .map_err(|error| AppError::Internal(error.into()))?;
        let mut temp = File::from_std(handle);
        let mut length = 0;
        while let Some(chunk) = field.chunk().await.map_err(|_| invalid_form())? {
            length += chunk.len();
            if length > FILE_MAX {
                return Err(invalid_form());
            }
            temp.write_all(&chunk)
                .await
                .map_err(|error| AppError::Internal(error.into()))?;
        }
        if length == 0 {
            return Err(invalid_form());
        }
        temp.flush()
            .await
            .map_err(|error| AppError::Internal(error.into()))?;
        temp.rewind()
            .await
            .map_err(|error| AppError::Internal(error.into()))?;
        files.push(Incoming { name, temp });
    }
    let content = content.unwrap_or_default().trim().to_owned();
    if !(2..=3000).contains(&content.chars().count()) || files.is_empty() {
        return Err(invalid_form());
    }
    Ok((content, files))
}

fn mime_for(name: &str, bytes: &[u8]) -> AppResult<&'static str> {
    let reject = || AppError::Validation("Định dạng tệp đính kèm không hợp lệ.".into());
    let detected = validate_upload_magic_bytes(name, bytes).map_err(|_| reject())?;
    let ext = name
        .rsplit_once('.')
        .map(|(_, ext)| ext.to_ascii_lowercase())
        .ok_or_else(reject)?;
    let ole = bytes.starts_with(b"\xd0\xcf\x11\xe0\xa1\xb1\x1a\xe1");
    let mp4 = bytes.get(4..8) == Some(b"ftyp");
    let mime = match ext.as_str() {
        "pdf" if detected == "application/pdf" => detected,
        "png" if detected == "image/png" => detected,
        "jpg" | "jpeg" if detected == "image/jpeg" => detected,
        "webp" if detected == "image/webp" => detected,
        "gif" if bytes.starts_with(b"GIF87a") || bytes.starts_with(b"GIF89a") => "image/gif",
        "doc" if ole => "application/msword",
        "xls" if ole => "application/vnd.ms-excel",
        "ppt" if ole => "application/vnd.ms-powerpoint",
        "docx" if detected == "application/zip" => {
            "application/vnd.openxmlformats-officedocument.wordprocessingml.document"
        }
        "xlsx" if detected == "application/zip" => {
            "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet"
        }
        "pptx" if detected == "application/zip" => {
            "application/vnd.openxmlformats-officedocument.presentationml.presentation"
        }
        "zip" if detected == "application/zip" => detected,
        "rar" if bytes.starts_with(b"Rar!\x1a\x07") => "application/vnd.rar",
        "7z" if bytes.starts_with(b"7z\xbc\xaf\x27\x1c") => "application/x-7z-compressed",
        "mp3"
            if bytes.starts_with(b"ID3")
                || bytes.first() == Some(&255)
                    && bytes.get(1).is_some_and(|value| value & 0xe0 == 0xe0) =>
        {
            "audio/mpeg"
        }
        "wav" if bytes.starts_with(b"RIFF") && bytes.get(8..12) == Some(b"WAVE") => "audio/wav",
        "ogg" if bytes.starts_with(b"OggS") => "audio/ogg",
        "m4a" if mp4 => "audio/mp4",
        "aac"
            if bytes.first() == Some(&255)
                && bytes.get(1).is_some_and(|value| value & 0xf6 == 0xf0) =>
        {
            "audio/aac"
        }
        "caf" if bytes.starts_with(b"caff") => "audio/x-caf",
        "aif" | "aiff"
            if bytes.starts_with(b"FORM")
                && matches!(bytes.get(8..12), Some(b"AIFF" | b"AIFC")) =>
        {
            "audio/aiff"
        }
        "mp4" | "m4v" if mp4 => "video/mp4",
        "mov" if mp4 => "video/quicktime",
        "webm" if bytes.starts_with(b"\x1a\x45\xdf\xa3") => "video/webm",
        "txt" | "csv" if !bytes.contains(&0) && std::str::from_utf8(bytes).is_ok() => {
            if ext == "csv" {
                "text/csv"
            } else {
                "text/plain"
            }
        }
        _ => return Err(reject()),
    };
    Ok(mime)
}

#[derive(FromRow)]
struct ClassOwner {
    owner_teacher_id: u64,
    workspace_id: Option<u64>,
    name: String,
}

struct Prepared {
    public_id: String,
    drive_id: String,
    storage_key: String,
    key_hash: String,
    checksum: String,
    name: String,
    mime: &'static str,
    size: usize,
}

struct UploadBatch {
    storage: Option<StorageSession>,
    files: Vec<Prepared>,
}

impl Drop for UploadBatch {
    fn drop(&mut self) {
        if let Some(storage) = self.storage.take() {
            let files = std::mem::take(&mut self.files);
            if !files.is_empty() {
                tokio::spawn(async move {
                    for file in files {
                        if storage.delete(&file.drive_id).await.is_err() {
                            tracing::warn!("class feed attachment rollback needs reconciliation");
                        }
                    }
                });
            }
        }
    }
}

async fn class_folder(
    state: &AppState,
    storage: &StorageSession,
    owner: &ClassOwner,
    class_id: u64,
) -> AppResult<String> {
    let mut conn = state.db.acquire().await?;
    conn.close_on_drop();
    let lock = format!("easyconnect:feed-folder:{class_id}");
    let acquired: Option<i64> = sqlx::query_scalar("SELECT GET_LOCK(?, 10)")
        .bind(lock)
        .fetch_one(&mut *conn)
        .await?;
    if acquired != Some(1) {
        return Err(AppError::Conflict(
            "Thư mục lớp đang được chuẩn bị. Hãy thử lại.".into(),
        ));
    }
    if let Some(account) = &storage.account {
        let existing: Option<(String, Option<String>)> = sqlx::query_as(
            "SELECT folder_id, documents_folder_id FROM teacher_class_drive_folders
             WHERE teacher_id = ? AND BINARY drive_account_id = BINARY ? AND class_id = ?",
        )
        .bind(owner.owner_teacher_id)
        .bind(account)
        .bind(class_id)
        .fetch_optional(&mut *conn)
        .await?;
        let (class_folder, documents) = match existing {
            Some((folder, documents)) => (folder, documents),
            None => (storage.folder(&storage.root, &owner.name).await?, None),
        };
        if let Some(documents) = documents {
            return Ok(documents);
        }
        let documents = storage.folder(&class_folder, "Documents").await?;
        sqlx::query(
            "INSERT INTO teacher_class_drive_folders (teacher_id, drive_account_id, class_id, folder_id, folder_name,
              documents_folder_id, created_at, updated_at) VALUES (?, ?, ?, ?, ?, ?, NOW(), NOW())
              ON DUPLICATE KEY UPDATE documents_folder_id = VALUES(documents_folder_id), updated_at = NOW()",
        ).bind(owner.owner_teacher_id).bind(account).bind(class_id).bind(class_folder).bind(&owner.name)
         .bind(&documents).execute(&mut *conn).await?;
        return Ok(documents);
    }
    let units = storage.folder(&storage.root, "Units").await?;
    let unit = storage
        .folder(&units, &format!("DV_{}", owner.workspace_id.unwrap_or(1)))
        .await?;
    let classes = storage.folder(&unit, "Classes").await?;
    let class = storage
        .folder(&classes, &format!("CLASS_{class_id}"))
        .await?;
    let feed = storage.folder(&class, "BangTin").await?;
    storage
        .folder(&feed, &chrono::Utc::now().format("%Y-%m").to_string())
        .await
}

pub(super) async fn create_with_files(
    state: AppState,
    auth: AuthContext,
    class: String,
    form: Multipart,
) -> AppResult<Json<ApiResponse<PostDto>>> {
    let (content, files) = read_form(form).await?;
    let mut conn = state.db.acquire().await?;
    let scope = access(&mut conn, &auth, &class, false).await?;
    require_posting(&scope)?;
    let owner: ClassOwner =
        sqlx::query_as("SELECT owner_teacher_id, workspace_id, name FROM classes WHERE id = ?")
            .bind(scope.id)
            .fetch_one(&mut *conn)
            .await?;
    drop(conn);
    let storage = StorageSession::for_upload(&state, owner.owner_teacher_id).await?;
    let folder = class_folder(&state, &storage, &owner, scope.id).await?;
    let mut batch = UploadBatch {
        storage: Some(storage),
        files: vec![],
    };
    let session = batch.storage.as_ref().ok_or_else(invalid_form)?;
    for mut item in files {
        let mut data = Vec::new();
        item.temp
            .read_to_end(&mut data)
            .await
            .map_err(|error| AppError::Internal(error.into()))?;
        let mime = mime_for(&item.name, &data)?;
        if session.account.is_none() {
            let scanner = state.config.upload_clamav_addr.as_deref().ok_or_else(|| {
                AppError::ServiceUnavailable(
                    "Chưa có bộ quét an toàn cho kho lưu trữ hệ thống.".into(),
                )
            })?;
            scan_clamav(scanner, &data).await?;
        }
        let public_id = new_public_id();
        let extension = item
            .name
            .rsplit_once('.')
            .map(|(_, ext)| ext.to_ascii_lowercase())
            .ok_or_else(invalid_form)?;
        let name = format!("{public_id}.{extension}");
        let storage_key = format!("bang_tin/{class}/{name}");
        let key_hash = hex::encode(Sha256::digest(storage_key.as_bytes()));
        let checksum = hex::encode(Sha256::digest(&data));
        let size = data.len();
        let metadata = json!({
            "name": name, "parents": [&folder], "mimeType": mime,
            "appProperties": {
                "ec_disk":"local", "ec_key":key_hash, "ec_sha256":checksum,
                "ec_unit_id":owner.workspace_id.unwrap_or(1).to_string(), "ec_owner_type":"class",
                "ec_owner_id":scope.id.to_string(), "ec_category":"bang_tin"
            }
        });
        let drive_id = session.upload(&metadata, mime, Bytes::from(data)).await?;
        batch.files.push(Prepared {
            public_id,
            drive_id,
            storage_key,
            key_hash,
            checksum,
            name: item.name,
            mime,
            size,
        });
    }
    // Keep ownership of the remote files until the SQL commit outcome is known, even if the caller disconnects.
    tokio::spawn(persist(state, auth, class, content, owner, folder, batch))
        .await
        .map_err(|error| AppError::Internal(error.into()))?
}

async fn persist(
    state: AppState,
    auth: AuthContext,
    class: String,
    content: String,
    owner: ClassOwner,
    folder: String,
    mut batch: UploadBatch,
) -> AppResult<Json<ApiResponse<PostDto>>> {
    let session = batch.storage.as_ref().ok_or_else(invalid_form)?;
    let mut tx = state.db.begin().await?;
    let scope = access(&mut tx, &auth, &class, true).await?;
    require_posting(&scope)?;
    let current: ClassOwner =
        sqlx::query_as("SELECT owner_teacher_id, workspace_id, name FROM classes WHERE id = ?")
            .bind(scope.id)
            .fetch_one(&mut *tx)
            .await?;
    if current.owner_teacher_id != owner.owner_teacher_id
        || current.workspace_id != owner.workspace_id
    {
        return Err(AppError::Conflict(
            "Quyền sở hữu lớp đã thay đổi. Vui lòng thử lại.".into(),
        ));
    }
    if let Some(account) = &session.account {
        let active: Option<u64> = sqlx::query_scalar(
            "SELECT id FROM user_google_connections WHERE user_id = ? AND provider = 'google_drive' AND status = 'ACTIVE'
             AND revoked_at IS NULL AND BINARY google_account_id = BINARY ? LIMIT 1 FOR UPDATE",
        ).bind(owner.owner_teacher_id).bind(account).fetch_optional(&mut *tx).await?;
        if active.is_none() {
            return Err(AppError::Conflict(
                "Tài khoản Google Drive đã thay đổi. Vui lòng thử lại.".into(),
            ));
        }
    }
    let public_id = new_public_id();
    let author = if scope.is_staff { "TEACHER" } else { "STUDENT" };
    let unit_id = owner.workspace_id.unwrap_or(1);
    let post = sqlx::query(
        "INSERT INTO class_posts (public_id, class_id, unit_id, user_id, author_type, author_id, content,
          is_pinned, is_hidden, created_at, updated_at) VALUES (?, ?, ?, ?, ?, ?, ?, 0, 0, NOW(), NOW())",
    ).bind(&public_id).bind(scope.id).bind(unit_id).bind(auth.user_id).bind(author).bind(auth.user_id)
     .bind(content).execute(&mut *tx).await?.last_insert_id();
    let target = if session.account.is_some() {
        "teacher"
    } else {
        "system"
    };
    let drive_owner = session.account.as_ref().map(|_| owner.owner_teacher_id);
    let mut attachments = Vec::new();
    let mut metadata = Vec::new();
    for file in &batch.files {
        sqlx::query(
            "INSERT INTO drive_objects (public_id, disk, key_hash, storage_key, storage_target, drive_owner_id,
              drive_account_id, drive_file_id, folder_id, unit_id, owner_type, owner_id, category, business_type, business_id,
              mime_type, file_size, sha256, uploaded_by, status, migration_status, created_at, updated_at)
             VALUES (?, 'local', ?, ?, ?, ?, ?, ?, ?, ?, 'class', ?, 'bang_tin', 'class_post', ?, ?, ?, ?, ?, 'ready', 'completed', NOW(), NOW())",
        ).bind(new_public_id()).bind(&file.key_hash).bind(&file.storage_key).bind(target).bind(drive_owner)
         .bind(&session.account).bind(&file.drive_id).bind(&folder).bind(unit_id).bind(scope.id).bind(scope.id)
         .bind(file.mime).bind(file.size as u64).bind(&file.checksum).bind(auth.user_id).execute(&mut *tx).await?;
        sqlx::query(
            "INSERT INTO class_post_attachments (public_id, class_id, post_id, drive_file_id, storage_target, drive_owner_id,
              drive_account_id, original_filename, mime_type, file_size, uploaded_by, created_at, updated_at)
             VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, NOW(), NOW())",
        ).bind(&file.public_id).bind(scope.id).bind(post).bind(&file.drive_id).bind(target).bind(drive_owner)
         .bind(&session.account).bind(&file.name).bind(file.mime).bind(file.size as u64).bind(auth.user_id).execute(&mut *tx).await?;
        metadata.push(
            json!({"public_id":file.public_id,"name":file.name,"mime":file.mime,"size":file.size,
            "drive_file_id":file.drive_id,"storage_key":file.storage_key}),
        );
        attachments.push(AttachmentDto {
            post_public_id: public_id.clone(),
            public_id: file.public_id.clone(),
            name: file.name.clone(),
            mime: file.mime.into(),
            size: file.size as u64,
        });
    }
    sqlx::query("UPDATE class_posts SET attachments = ? WHERE id = ?")
        .bind(sqlx::types::Json(metadata))
        .bind(post)
        .execute(&mut *tx)
        .await?;
    let mut created = find_post(&mut tx, &auth, &scope, &public_id).await?;
    created.attachments = attachments;
    tx.commit().await?;
    batch.storage = None;
    record_audit(
        &state.db,
        Some(auth.user_id),
        "CLASS_FEED_POST_CREATE",
        Some("class"),
        Some(scope.id),
        json!({"post_public_id":public_id,"attachments_count":created.attachments.len()}),
        None,
        None,
    )
    .await;
    Ok(Json(ApiResponse::ok(created)))
}

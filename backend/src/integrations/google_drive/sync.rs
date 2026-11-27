use super::{DriveTokenResp, drive_credentials};
use crate::app::AppState;
use crate::error::{AppError, AppResult};
use crate::modules::auth::AuthContext;
use crate::security::crypto::{decrypt_token_compat, encrypt_gcm};
use crate::shared::{ApiResponse, is_valid_public_id, new_public_id};
use axum::extract::{Path, State};
use axum::{Json, Router, routing::post};
use chrono::{DateTime, Duration, Utc};
use reqwest::{Client, StatusCode};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use sqlx::{FromRow, MySqlConnection};

const FILES: &str = "https://www.googleapis.com/drive/v3/files";
const UPLOAD: &str = "https://www.googleapis.com/upload/drive/v3/files";
const FOLDER: &str = "application/vnd.google-apps.folder";
const FILE_NAME: &str = "class.json";

pub(super) fn router() -> Router<AppState> {
    Router::new().route(
        "/api/v1/google-drive/classes/{class}/sync-metadata",
        post(sync_class),
    )
}

#[derive(FromRow, Serialize)]
struct ClassExport {
    #[serde(skip)]
    id: u64,
    #[serde(rename = "class_id")]
    public_id: String,
    name: String,
    subject: Option<String>,
    grade: Option<String>,
    school_year: Option<String>,
    description: Option<String>,
    status: String,
    join_policy: String,
    allow_student_posts: bool,
    created_at: Option<DateTime<Utc>>,
    updated_at: Option<DateTime<Utc>>,
}

#[derive(FromRow)]
struct Connection {
    id: u64,
    google_account_id: String,
    root_easyconnect_folder_id: String,
    access_token_encrypted: Option<String>,
    refresh_token_encrypted: String,
    expires_at: Option<DateTime<Utc>>,
}

struct Drive<'a> {
    http: &'a Client,
    token: &'a str,
}

#[derive(Deserialize)]
struct RemoteFile {
    id: String,
    #[serde(default)]
    parents: Vec<String>,
    #[serde(default, rename = "mimeType")]
    mime_type: String,
    #[serde(default)]
    trashed: bool,
}

async fn sync_class(
    State(state): State<AppState>,
    auth: AuthContext,
    Path(class): Path<String>,
) -> AppResult<Json<ApiResponse<Value>>> {
    auth.require_role("teacher")?;
    if !is_valid_public_id(&class) {
        return Err(AppError::NotFound("Không tìm thấy lớp.".into()));
    }
    let classroom = sqlx::query_as::<_, ClassExport>(
        "SELECT id, public_id, name, subject, grade, school_year, description, status, join_policy,
                (allow_student_posts <> 0) AS allow_student_posts, created_at, updated_at
         FROM classes WHERE public_id = ? AND owner_teacher_id = ? AND (workspace_id = ? OR workspace_id IS NULL)",
    ).bind(&class).bind(auth.user_id).bind(auth.active_workspace_id)
        .fetch_optional(&state.db).await?
        .ok_or_else(|| AppError::NotFound("Không tìm thấy lớp bạn sở hữu trong không gian này.".into()))?;
    drive_credentials(&state)?;

    let http = Client::builder()
        .redirect(reqwest::redirect::Policy::none())
        .timeout(std::time::Duration::from_secs(7))
        .build()
        .map_err(|error| AppError::Internal(error.into()))?;
    let mut db = state.db.acquire().await?;
    db.close_on_drop(); // Connection-scoped lock is released even when the HTTP request is cancelled.
    let lock = format!("easyconnect:drive:{}", auth.public_id);
    let acquired: Option<i64> = sqlx::query_scalar("SELECT GET_LOCK(?, 0)")
        .bind(lock)
        .fetch_one(&mut *db)
        .await?;
    if acquired != Some(1) {
        return Err(AppError::Conflict(
            "Tài khoản đang có yêu cầu đồng bộ Drive.".into(),
        ));
    }
    let connection = sqlx::query_as::<_, Connection>(
        "SELECT id, google_account_id, root_easyconnect_folder_id, access_token_encrypted, refresh_token_encrypted, expires_at
         FROM user_google_connections WHERE user_id = ? AND provider = 'google_drive' AND status = 'ACTIVE'
           AND google_account_id IS NOT NULL AND root_easyconnect_folder_id IS NOT NULL AND refresh_token_encrypted IS NOT NULL",
    ).bind(auth.user_id).fetch_optional(&mut *db).await?
        .ok_or_else(|| AppError::Conflict("Hãy kết nối Drive cá nhân trước khi đồng bộ.".into()))?;
    let token = access_token(&state, &mut db, &http, &connection).await?;
    let drive = Drive {
        http: &http,
        token: &token,
    };
    let stored_folder: Option<String> = sqlx::query_scalar(
        "SELECT folder_id FROM teacher_class_drive_folders WHERE teacher_id = ? AND drive_account_id = ? AND class_id = ?",
    ).bind(auth.user_id).bind(&connection.google_account_id).bind(classroom.id)
        .fetch_optional(&mut *db).await?;
    let folder = drive
        .class_folder(
            &connection.root_easyconnect_folder_id,
            &classroom,
            stored_folder,
        )
        .await?;
    let folder_url = format!("https://drive.google.com/drive/folders/{folder}");
    sqlx::query(
        "INSERT INTO teacher_class_drive_folders (teacher_id, drive_account_id, class_id, folder_id, folder_name, web_view_link, created_at, updated_at)
         VALUES (?, ?, ?, ?, ?, ?, NOW(), NOW())
         ON DUPLICATE KEY UPDATE
           lessons_folder_id = IF(folder_id = VALUES(folder_id), lessons_folder_id, NULL),
           documents_folder_id = IF(folder_id = VALUES(folder_id), documents_folder_id, NULL),
           assignments_folder_id = IF(folder_id = VALUES(folder_id), assignments_folder_id, NULL),
           folder_id = VALUES(folder_id), folder_name = VALUES(folder_name), web_view_link = VALUES(web_view_link), updated_at = NOW()",
    ).bind(auth.user_id).bind(&connection.google_account_id).bind(classroom.id)
        .bind(&folder).bind(&classroom.name).bind(&folder_url).execute(&mut *db).await?;
    let synced_at = Utc::now();
    let mut payload =
        serde_json::to_value(&classroom).map_err(|error| AppError::Internal(error.into()))?;
    payload["schema_version"] = json!("1.0");
    payload["exported_at"] = json!(synced_at);
    let content = payload.to_string();
    let file = drive.write_metadata(&folder, &content).await?;

    let mut tx = sqlx::Connection::begin(&mut *db).await?;
    let active = sqlx::query(
        "UPDATE user_google_connections SET last_synced_at = ?, updated_at = NOW()
         WHERE id = ? AND google_account_id = ? AND status = 'ACTIVE' AND revoked_at IS NULL",
    )
    .bind(synced_at)
    .bind(connection.id)
    .bind(&connection.google_account_id)
    .execute(&mut *tx)
    .await?;
    if active.rows_affected() == 0 {
        let still_active: bool = sqlx::query_scalar(
            "SELECT EXISTS(SELECT 1 FROM user_google_connections WHERE id = ? AND google_account_id = ? AND status = 'ACTIVE' AND revoked_at IS NULL)",
        ).bind(connection.id).bind(&connection.google_account_id).fetch_one(&mut *tx).await?;
        if !still_active {
            return Err(AppError::Conflict(
                "Tài khoản Drive đã thay đổi trong lúc đồng bộ.".into(),
            ));
        }
    }
    let public_id = new_public_id();
    let log_id = sqlx::query(
        "INSERT INTO teacher_drive_sync_logs
         (public_id, teacher_id, class_id, sync_type, status, total_classes, processed_classes, total_files, synced_files, started_at, completed_at, created_at, updated_at)
         VALUES (?, ?, ?, 'CLASS_METADATA', 'COMPLETED', 1, 1, 1, 1, ?, NOW(), NOW(), NOW())",
    ).bind(&public_id).bind(auth.user_id).bind(classroom.id).bind(synced_at)
        .execute(&mut *tx).await?.last_insert_id();
    sqlx::query(
        "INSERT INTO teacher_drive_sync_items
         (sync_log_id, teacher_id, drive_account_id, class_id, item_type, item_key, target_file_id, file_name, file_size, checksum, status, synced_at, created_at, updated_at)
         VALUES (?, ?, ?, ?, 'class_metadata', 'class_metadata', ?, ?, ?, ?, 'synced', NOW(), NOW(), NOW())
         ON DUPLICATE KEY UPDATE sync_log_id = VALUES(sync_log_id), target_file_id = VALUES(target_file_id),
           file_size = VALUES(file_size), checksum = VALUES(checksum), status = 'synced', error_message = NULL, synced_at = NOW(), updated_at = NOW()",
    ).bind(log_id).bind(auth.user_id).bind(&connection.google_account_id).bind(classroom.id)
        .bind(file).bind(FILE_NAME).bind(content.len() as u64).bind(hex::encode(Sha256::digest(content.as_bytes())))
        .execute(&mut *tx).await?;
    tx.commit().await?;
    Ok(Json(ApiResponse::ok(
        json!({"public_id":public_id,"folder_url":folder_url,"synced_at":synced_at}),
    )))
}

async fn access_token(
    state: &AppState,
    db: &mut MySqlConnection,
    http: &Client,
    connection: &Connection,
) -> AppResult<String> {
    let (client, secret, _, key) = drive_credentials(state)?;
    let legacy_key = state.config.legacy_laravel_app_key.as_deref();
    if connection
        .expires_at
        .is_some_and(|expiry| expiry > Utc::now() + Duration::minutes(2))
        && let Some(encrypted) = &connection.access_token_encrypted
        && let Ok((token, _)) = decrypt_token_compat(encrypted, Some(key), legacy_key)
    {
        return Ok(token);
    }
    let (refresh, legacy) = decrypt_token_compat(
        &connection.refresh_token_encrypted,
        Some(key),
        legacy_key,
    )
    .map_err(|_| {
        AppError::Conflict("Hãy kết nối lại tài khoản Drive để làm mới quyền truy cập.".into())
    })?;
    let response = http
        .post("https://oauth2.googleapis.com/token")
        .form(&[
            ("client_id", client),
            ("client_secret", secret),
            ("refresh_token", refresh.as_str()),
            ("grant_type", "refresh_token"),
        ])
        .send()
        .await
        .map_err(|_| remote_error())?;
    if !response.status().is_success() {
        let body: Value = response.json().await.unwrap_or_default();
        if body["error"] == "invalid_grant" {
            sqlx::query(
                "UPDATE user_google_connections SET status = 'REVOKED', revoked_at = NOW(),
                   access_token_encrypted = NULL, refresh_token_encrypted = NULL, updated_at = NOW()
                 WHERE id = ? AND status = 'ACTIVE' AND BINARY refresh_token_encrypted = BINARY ?",
            )
            .bind(connection.id)
            .bind(&connection.refresh_token_encrypted)
            .execute(&mut *db)
            .await?;
            return Err(AppError::Conflict(
                "Quyền Google Drive đã hết hạn. Hãy kết nối lại.".into(),
            ));
        }
        return Err(remote_error());
    }
    let token: DriveTokenResp = response.json().await.map_err(|_| remote_error())?;
    let refresh = if let Some(rotated) = token.refresh_token {
        encrypt_gcm(&rotated, key)?
    } else if legacy {
        encrypt_gcm(&refresh, key)?
    } else {
        connection.refresh_token_encrypted.clone()
    };
    let changed = sqlx::query(
        "UPDATE user_google_connections SET access_token_encrypted = ?, refresh_token_encrypted = ?, expires_at = ?, updated_at = NOW()
         WHERE id = ? AND status = 'ACTIVE' AND BINARY refresh_token_encrypted = BINARY ?",
    ).bind(encrypt_gcm(&token.access_token, key)?).bind(refresh)
        .bind(Utc::now() + Duration::seconds(token.expires_in.unwrap_or(3600).clamp(1, 86_400)))
        .bind(connection.id).bind(&connection.refresh_token_encrypted).execute(db).await?;
    if changed.rows_affected() != 1 {
        return Err(AppError::Conflict(
            "Tài khoản Drive đã thay đổi. Hãy thử lại.".into(),
        ));
    }
    Ok(token.access_token)
}

pub(super) struct PersonalStorage {
    pub(super) token: String,
    pub(super) account: String,
    pub(super) root: String,
}

pub(super) async fn personal_storage(
    state: &AppState,
    http: &Client,
    owner: u64,
    expected_account: Option<&str>,
) -> AppResult<Option<PersonalStorage>> {
    let mut db = state.db.acquire().await?;
    let status: Option<String> = sqlx::query_scalar(
        "SELECT status FROM user_google_connections WHERE user_id = ? AND provider = 'google_drive' ORDER BY id DESC LIMIT 1",
    )
    .bind(owner).fetch_optional(&mut *db).await?;
    if expected_account.is_none()
        && status
            .as_deref()
            .is_none_or(|value| value == "DISCONNECTED")
    {
        return Ok(None);
    }
    let unavailable = || {
        AppError::ServiceUnavailable(
            "Hãy kết nối lại đúng tài khoản Google Drive cá nhân chứa tệp.".into(),
        )
    };
    let connection = sqlx::query_as::<_, Connection>(
        "SELECT id, google_account_id, COALESCE(root_easyconnect_folder_id, '') AS root_easyconnect_folder_id,
                access_token_encrypted, refresh_token_encrypted, expires_at
         FROM user_google_connections WHERE user_id = ? AND provider = 'google_drive' AND status = 'ACTIVE'
           AND revoked_at IS NULL AND google_account_id IS NOT NULL AND refresh_token_encrypted IS NOT NULL
           AND (? IS NULL OR BINARY google_account_id = BINARY ?) ORDER BY id DESC LIMIT 1",
    )
    .bind(owner).bind(expected_account).bind(expected_account).fetch_optional(&mut *db).await?
    .ok_or_else(unavailable)?;
    let scopes: Option<String> =
        sqlx::query_scalar("SELECT CAST(scopes AS CHAR) FROM user_google_connections WHERE id = ?")
            .bind(connection.id)
            .fetch_one(&mut *db)
            .await?;
    let scopes = scopes.unwrap_or_default();
    let values: Vec<String> = serde_json::from_str(&scopes)
        .unwrap_or_else(|_| scopes.split_ascii_whitespace().map(str::to_owned).collect());
    if !values.iter().any(|scope| {
        matches!(
            scope.as_str(),
            "https://www.googleapis.com/auth/drive.file" | "https://www.googleapis.com/auth/drive"
        )
    }) {
        return Err(unavailable());
    }
    let token = access_token(state, &mut db, http, &connection).await?;
    Ok(Some(PersonalStorage {
        token,
        account: connection.google_account_id,
        root: connection.root_easyconnect_folder_id,
    }))
}

impl Drive<'_> {
    async fn find_child(&self, parent: &str, predicate: &str) -> AppResult<Option<String>> {
        let q = format!("'{parent}' in parents and trashed = false and {predicate}");
        let value: Value = self
            .http
            .get(FILES)
            .bearer_auth(self.token)
            .query(&[
                ("q", q.as_str()),
                ("fields", "files(id),nextPageToken"),
                ("pageSize", "2"),
                ("spaces", "drive"),
            ])
            .send()
            .await
            .and_then(reqwest::Response::error_for_status)
            .map_err(|_| remote_error())?
            .json()
            .await
            .map_err(|_| remote_error())?;
        let files = value["files"].as_array().ok_or_else(remote_error)?;
        if files.len() > 1 || value["nextPageToken"].is_string() {
            return Err(AppError::Conflict(
                "Drive có nhiều mục trùng tên hoặc mã lớp. Hãy kiểm tra thư mục lớp.".into(),
            ));
        }
        files
            .first()
            .map(|item| extract_id(&item["id"]))
            .transpose()
    }

    async fn class_folder(
        &self,
        root: &str,
        classroom: &ClassExport,
        stored: Option<String>,
    ) -> AppResult<String> {
        if !valid_id(root) {
            return Err(AppError::Conflict(
                "Hãy kết nối lại để xác định thư mục Drive.".into(),
            ));
        }
        if let Some(id) = stored.filter(|id| valid_id(id)) {
            let response = self
                .http
                .get(format!("{FILES}/{id}"))
                .bearer_auth(self.token)
                .query(&[("fields", "id,mimeType,parents,trashed")])
                .send()
                .await
                .map_err(|_| remote_error())?;
            if response.status().is_success() {
                let meta: RemoteFile = response.json().await.map_err(|_| remote_error())?;
                if meta.id == id
                    && !meta.trashed
                    && meta.mime_type == FOLDER
                    && meta.parents.iter().any(|parent| parent == root)
                {
                    return Ok(id);
                }
            } else if response.status() != StatusCode::NOT_FOUND {
                return Err(remote_error());
            }
        }
        let key = format!(
            "mimeType = '{FOLDER}' and appProperties has {{ key='easyconnect_class' and value='{}' }}",
            classroom.public_id
        );
        if let Some(id) = self.find_child(root, &key).await? {
            return Ok(id);
        }
        let response: Value = self.http.post(FILES).bearer_auth(self.token).query(&[("fields","id")])
            .json(&json!({"name":classroom.name,"parents":[root],"mimeType":FOLDER,"appProperties":{"easyconnect_class":classroom.public_id}}))
            .send().await.and_then(reqwest::Response::error_for_status).map_err(|_| remote_error())?
            .json().await.map_err(|_| remote_error())?;
        extract_id(&response["id"])
    }

    async fn write_metadata(&self, folder: &str, content: &str) -> AppResult<String> {
        let found = self
            .find_child(
                folder,
                "name = 'class.json' and mimeType = 'application/json'",
            )
            .await?;
        let upload = if let Some(id) = found {
            self.http
                .patch(format!("{UPLOAD}/{id}"))
                .query(&[("uploadType", "media")])
                .header(reqwest::header::CONTENT_TYPE, "application/json")
                .body(content.to_owned())
        } else {
            let boundary = format!("easyconnect_{}", new_public_id());
            let metadata =
                json!({"name":FILE_NAME,"parents":[folder],"mimeType":"application/json"});
            let body = format!(
                "--{boundary}\r\nContent-Type: application/json; charset=UTF-8\r\n\r\n{metadata}\r\n--{boundary}\r\nContent-Type: application/json\r\n\r\n{content}\r\n--{boundary}--\r\n"
            );
            self.http
                .post(UPLOAD)
                .query(&[("uploadType", "multipart")])
                .header(
                    reqwest::header::CONTENT_TYPE,
                    format!("multipart/related; boundary={boundary}"),
                )
                .body(body)
        };
        let result: Value = upload
            .bearer_auth(self.token)
            .query(&[("fields", "id")])
            .send()
            .await
            .and_then(reqwest::Response::error_for_status)
            .map_err(|_| remote_error())?
            .json()
            .await
            .map_err(|_| remote_error())?;
        extract_id(&result["id"])
    }
}

fn valid_id(id: &str) -> bool {
    (1..=255).contains(&id.len())
        && id
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_'))
}

fn extract_id(value: &Value) -> AppResult<String> {
    value
        .as_str()
        .filter(|id| valid_id(id))
        .map(str::to_owned)
        .ok_or_else(remote_error)
}

fn remote_error() -> AppError {
    AppError::BadGateway("Không thể hoàn thành thao tác Google Drive lúc này.".into())
}

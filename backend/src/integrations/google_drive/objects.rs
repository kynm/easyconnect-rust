use super::sync::personal_storage;
use super::{DRIVE_DEFAULT_CHUNK_BYTES, DRIVE_MULTIPART_THRESHOLD_BYTES, DriveTokenResp};
use crate::app::AppState;
use crate::error::{AppError, AppResult};
use crate::integrations::google_auth::url_encode;
use axum::body::{Body, Bytes};
use axum::http::{HeaderMap, HeaderValue, StatusCode, header};
use axum::response::{IntoResponse, Response};
use base64::Engine;
use base64::engine::general_purpose::{STANDARD, URL_SAFE_NO_PAD};
use chrono::Utc;
use reqwest::Client;
use ring::{rand::SystemRandom, signature};
use serde::Deserialize;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use sqlx::{FromRow, MySqlConnection};
use std::time::Duration;
use tokio::sync::Mutex;

const TOKEN_URL: &str = "https://oauth2.googleapis.com/token";
const FILES: &str = "https://www.googleapis.com/drive/v3/files";
const UPLOAD: &str = "https://www.googleapis.com/upload/drive/v3/files";
const FOLDER: &str = "application/vnd.google-apps.folder";

pub(crate) struct StorageSession {
    http: Client,
    token: String,
    pub(crate) root: String,
    pub(crate) account: Option<String>,
}

struct CachedSystemToken {
    fingerprint: [u8; 32],
    value: String,
    expires_at: i64,
}

static SYSTEM_TOKEN: Mutex<Option<CachedSystemToken>> = Mutex::const_new(None);

#[derive(Deserialize)]
struct ServiceAccount {
    client_email: String,
    private_key: String,
}

fn configuration_error() -> AppError {
    AppError::ServiceUnavailable("Google Drive hệ thống chưa được cấu hình để truy cập tệp.".into())
}

fn remote_error() -> AppError {
    AppError::BadGateway("Không thể xử lý tệp trên Google Drive. Vui lòng thử lại.".into())
}

fn missing_file() -> AppError {
    AppError::NotFound("Không tìm thấy tệp đính kèm.".into())
}

fn http_client() -> AppResult<Client> {
    Client::builder()
        .redirect(reqwest::redirect::Policy::none())
        .connect_timeout(Duration::from_secs(7))
        .read_timeout(Duration::from_secs(25))
        .build()
        .map_err(|_| remote_error())
}

fn jwt(account: &ServiceAccount, issued_at: i64) -> AppResult<String> {
    let key = account.private_key.trim();
    let encoded = key
        .strip_prefix("-----BEGIN PRIVATE KEY-----")
        .and_then(|text| text.strip_suffix("-----END PRIVATE KEY-----"))
        .ok_or_else(configuration_error)?;
    let der = STANDARD
        .decode(encoded.lines().map(str::trim).collect::<String>())
        .map_err(|_| configuration_error())?;
    let rsa = signature::RsaKeyPair::from_pkcs8(&der).map_err(|_| configuration_error())?;
    let claims = json!({
        "iss": account.client_email,
        "scope": "https://www.googleapis.com/auth/drive",
        "aud": TOKEN_URL,
        "iat": issued_at,
        "exp": issued_at + 3600
    });
    let input = format!(
        "{}.{}",
        URL_SAFE_NO_PAD.encode(br#"{"alg":"RS256","typ":"JWT"}"#),
        URL_SAFE_NO_PAD.encode(claims.to_string())
    );
    let mut signed = vec![0; rsa.public().modulus_len()];
    rsa.sign(
        &signature::RSA_PKCS1_SHA256,
        &SystemRandom::new(),
        input.as_bytes(),
        &mut signed,
    )
    .map_err(|_| configuration_error())?;
    Ok(format!("{input}.{}", URL_SAFE_NO_PAD.encode(signed)))
}

async fn system_token(state: &AppState, http: &Client) -> AppResult<String> {
    let config = &state.config.drive_system;
    let mode = config.mode.as_deref().unwrap_or("oauth");
    let credential;
    let mut key = Sha256::new();
    key.update(mode);
    let oauth;
    match mode {
        "oauth" => {
            let id = config
                .client_id
                .as_deref()
                .ok_or_else(configuration_error)?;
            let secret = config
                .client_secret
                .as_deref()
                .ok_or_else(configuration_error)?;
            let refresh = config
                .refresh_token
                .as_deref()
                .ok_or_else(configuration_error)?;
            for value in [id, secret, refresh] {
                key.update([0]);
                key.update(value);
            }
            oauth = Some([
                ("client_id", id),
                ("client_secret", secret),
                ("refresh_token", refresh),
                ("grant_type", "refresh_token"),
            ]);
            credential = None;
        }
        "service_account" => {
            let payload = if let Some(inline) = &config.service_account_json {
                inline.to_owned()
            } else if let Some(path) = &config.service_account_key_path {
                tokio::fs::read_to_string(path)
                    .await
                    .map_err(|_| configuration_error())?
            } else {
                return Err(configuration_error());
            };
            key.update(&payload);
            credential = Some(payload);
            oauth = None;
        }
        _ => return Err(configuration_error()),
    }
    let fingerprint: [u8; 32] = key.finalize().into();
    let mut cached = SYSTEM_TOKEN.lock().await;
    let now = Utc::now().timestamp();
    if let Some(cached) = cached
        .as_ref()
        .filter(|entry| entry.fingerprint == fingerprint && entry.expires_at > now + 120)
    {
        return Ok(cached.value.clone());
    }
    let request = if let Some(oauth) = oauth {
        http.post(TOKEN_URL).form(&oauth)
    } else {
        let account: ServiceAccount =
            serde_json::from_str(credential.as_deref().ok_or_else(configuration_error)?)
                .map_err(|_| configuration_error())?;
        let assertion = jwt(&account, now)?;
        http.post(TOKEN_URL).form(&[
            ("grant_type", "urn:ietf:params:oauth:grant-type:jwt-bearer"),
            ("assertion", &assertion),
        ])
    };
    let token: DriveTokenResp = request
        .send()
        .await
        .and_then(reqwest::Response::error_for_status)
        .map_err(|_| remote_error())?
        .json()
        .await
        .map_err(|_| remote_error())?;
    let value = token.access_token;
    *cached = Some(CachedSystemToken {
        fingerprint,
        value: value.clone(),
        expires_at: now + token.expires_in.unwrap_or(3600).clamp(1, 86_400),
    });
    Ok(value)
}

impl StorageSession {
    pub(crate) async fn stored(
        state: &AppState,
        target: &str,
        owner: u64,
        account: Option<&str>,
    ) -> AppResult<Self> {
        let http = http_client()?;
        if matches!(target, "teacher" | "GOOGLE_DRIVE_TEACHER") {
            let account = account.filter(|value| !value.is_empty()).ok_or_else(|| {
                AppError::ServiceUnavailable(
                    "Tệp Drive cá nhân cũ thiếu định danh tài khoản để đối soát.".into(),
                )
            })?;
            let credentials = personal_storage(state, &http, owner, Some(account))
                .await?
                .ok_or_else(configuration_error)?;
            return Ok(Self {
                http,
                token: credentials.token,
                root: credentials.root,
                account: Some(credentials.account),
            });
        }
        if !matches!(target, "system" | "GOOGLE_DRIVE_SYSTEM") {
            return Err(configuration_error());
        }
        Self::system(state, http).await
    }

    async fn system(state: &AppState, http: Client) -> AppResult<Self> {
        let token = system_token(state, &http).await?;
        let root = state
            .config
            .drive_system
            .root_folder_id
            .clone()
            .unwrap_or_default();
        Ok(Self {
            http,
            token,
            root,
            account: None,
        })
    }

    pub(crate) async fn for_upload(state: &AppState, owner: u64) -> AppResult<Self> {
        if !state.config.google_drive_enabled {
            return Err(AppError::ServiceUnavailable(
                "Kho Google Drive chưa được bật.".into(),
            ));
        }
        let http = http_client()?;
        if let Some(credentials) = personal_storage(state, &http, owner, None).await? {
            let mut session = Self {
                http,
                token: credentials.token,
                root: credentials.root,
                account: Some(credentials.account),
            };
            if session.root.is_empty() {
                let root = session.folder("root", "EasyConnect").await?;
                sqlx::query("UPDATE user_google_connections SET root_easyconnect_folder_id = ?, updated_at = NOW()
                    WHERE user_id = ? AND provider = 'google_drive' AND status = 'ACTIVE' AND BINARY google_account_id = BINARY ?
                      AND root_easyconnect_folder_id IS NULL")
                    .bind(&root).bind(owner).bind(&session.account).execute(&state.db).await?;
                session.root = root;
            }
            return Ok(session);
        }
        Self::system(state, http).await
    }

    pub(crate) async fn folder(&self, parent: &str, name: &str) -> AppResult<String> {
        if !valid_drive_id(parent) {
            return Err(configuration_error());
        }
        let escaped = name.replace('\\', "\\\\").replace('\'', "\\'");
        let q = format!(
            "'{parent}' in parents and trashed = false and mimeType = '{FOLDER}' and name = '{escaped}'"
        );
        let matches: Value = self
            .http
            .get(FILES)
            .bearer_auth(&self.token)
            .query(&[
                ("q", q.as_str()),
                ("fields", "files(id),nextPageToken"),
                ("pageSize", "2"),
                ("supportsAllDrives", "true"),
                ("includeItemsFromAllDrives", "true"),
            ])
            .send()
            .await
            .and_then(reqwest::Response::error_for_status)
            .map_err(|_| remote_error())?
            .json()
            .await
            .map_err(|_| remote_error())?;
        let files = matches["files"].as_array().ok_or_else(remote_error)?;
        if files.len() > 1 || matches["nextPageToken"].is_string() {
            return Err(AppError::Conflict(
                "Google Drive có nhiều thư mục trùng tên.".into(),
            ));
        }
        if let Some(folder) = files.first() {
            return response_id(folder);
        }
        let request = self
            .http
            .post(FILES)
            .bearer_auth(&self.token)
            .query(&[("supportsAllDrives", "true"), ("fields", "id")])
            .json(&json!({"name":name,"mimeType":FOLDER,"parents":[parent]}));
        let result: Value = request
            .send()
            .await
            .and_then(reqwest::Response::error_for_status)
            .map_err(|_| remote_error())?
            .json()
            .await
            .map_err(|_| remote_error())?;
        response_id(&result)
    }

    pub(crate) async fn upload(
        &self,
        metadata: &Value,
        mime: &str,
        data: Bytes,
    ) -> AppResult<String> {
        if data.len() <= DRIVE_MULTIPART_THRESHOLD_BYTES {
            let delimiter = format!("ec-{}", uuid::Uuid::new_v4().simple());
            let lead = format!(
                "--{delimiter}\r\nContent-Type: application/json; charset=UTF-8\r\n\r\n{metadata}\r\n--{delimiter}\r\nContent-Type: {mime}\r\n\r\n"
            );
            let tail = format!("\r\n--{delimiter}--\r\n");
            let mut payload = Vec::with_capacity(lead.len() + data.len() + tail.len());
            payload.extend_from_slice(lead.as_bytes());
            payload.extend_from_slice(&data);
            payload.extend_from_slice(tail.as_bytes());
            let result = self
                .http
                .post(UPLOAD)
                .bearer_auth(&self.token)
                .query(&[
                    ("uploadType", "multipart"),
                    ("supportsAllDrives", "true"),
                    ("fields", "id"),
                ])
                .header(
                    header::CONTENT_TYPE,
                    format!("multipart/related; boundary={delimiter}"),
                )
                .body(payload)
                .send()
                .await
                .and_then(reqwest::Response::error_for_status)
                .map_err(|_| remote_error())?;
            return parse_id(result).await;
        }
        let total = data.len();
        let start = self
            .http
            .post(UPLOAD)
            .bearer_auth(&self.token)
            .query(&[
                ("uploadType", "resumable"),
                ("supportsAllDrives", "true"),
                ("fields", "id"),
            ])
            .header("x-upload-content-type", mime)
            .header("x-upload-content-length", total)
            .json(metadata)
            .send()
            .await
            .and_then(reqwest::Response::error_for_status)
            .map_err(|_| remote_error())?;
        let upload_url = start
            .headers()
            .get(header::LOCATION)
            .and_then(|v| v.to_str().ok())
            .and_then(|url| reqwest::Url::parse(url).ok())
            .filter(|url| {
                url.scheme() == "https"
                    && url.host_str() == Some("www.googleapis.com")
                    && url.port().is_none()
                    && url.username().is_empty()
                    && url.password().is_none()
                    && url.path() == "/upload/drive/v3/files"
            })
            .ok_or_else(remote_error)?;
        let mut offset = 0;
        let mut interruptions = 0;
        while offset < total {
            let end = (offset + DRIVE_DEFAULT_CHUNK_BYTES).min(total);
            let response = self
                .http
                .put(upload_url.clone())
                .bearer_auth(&self.token)
                .header(
                    header::CONTENT_RANGE,
                    format!("bytes {offset}-{}/{total}", end - 1),
                )
                .header(header::CONTENT_TYPE, mime)
                .body(data.slice(offset..end))
                .send()
                .await
                .map_err(|_| remote_error())?;
            if response.status().is_success() {
                return parse_id(response).await;
            }
            if response.status().as_u16() != 308 {
                return Err(remote_error());
            }
            let next = response
                .headers()
                .get(header::RANGE)
                .and_then(|v| v.to_str().ok())
                .and_then(|range| range.strip_prefix("bytes=0-"))
                .and_then(|value| value.parse::<usize>().ok())
                .and_then(|end| end.checked_add(1))
                .unwrap_or(0);
            if next > end {
                return Err(remote_error());
            }
            if next != end {
                interruptions += 1;
                if interruptions > 3 {
                    return Err(remote_error());
                }
            }
            offset = next;
        }
        Err(remote_error())
    }

    pub(crate) async fn delete(&self, id: &str) -> AppResult<()> {
        if !valid_drive_id(id) {
            return Err(missing_file());
        }
        let response = self
            .http
            .delete(format!("{FILES}/{id}"))
            .bearer_auth(&self.token)
            .query(&[("supportsAllDrives", "true")])
            .send()
            .await
            .map_err(|_| remote_error())?;
        if response.status().is_success() || response.status() == StatusCode::NOT_FOUND {
            Ok(())
        } else {
            Err(remote_error())
        }
    }

    pub(crate) async fn stream(
        &self,
        file: &StoredBinary,
        requested: &HeaderMap,
        inline: bool,
    ) -> AppResult<Response> {
        if !valid_drive_id(&file.drive_file_id) {
            return Err(missing_file());
        }
        let inline = inline && previewable(&file.mime);
        let mut request = self
            .http
            .get(format!("{FILES}/{}", file.drive_file_id))
            .bearer_auth(&self.token)
            .query(&[("alt", "media"), ("supportsAllDrives", "true")]);
        if let Some(range) = requested.get(header::RANGE) {
            let value = range
                .to_str()
                .ok()
                .and_then(|value| super::parse_http_range(value, file.size));
            let Some((start, end)) = value else {
                return Ok((
                    StatusCode::RANGE_NOT_SATISFIABLE,
                    [(header::CACHE_CONTROL, "private, no-store")],
                )
                    .into_response());
            };
            request = request.header(header::RANGE, format!("bytes={start}-{end}"));
        }
        let result = request.send().await.map_err(|_| remote_error())?;
        let status = result.status();
        if status == StatusCode::NOT_FOUND {
            return Err(missing_file());
        }
        if status != StatusCode::OK && status != StatusCode::PARTIAL_CONTENT {
            return Err(remote_error());
        }
        let mut headers = HeaderMap::new();
        let disposition = if inline { "inline" } else { "attachment" };
        headers.insert(
            header::CONTENT_DISPOSITION,
            HeaderValue::from_str(&format!(
                "{disposition}; filename*=UTF-8''{}",
                url_encode(&file.name)
            ))
            .unwrap_or_else(|_| HeaderValue::from_static("attachment")),
        );
        headers.insert(
            header::CONTENT_TYPE,
            HeaderValue::from_str(&file.mime)
                .unwrap_or_else(|_| HeaderValue::from_static("application/octet-stream")),
        );
        headers.insert(
            header::CACHE_CONTROL,
            HeaderValue::from_static("private, no-store"),
        );
        headers.insert(
            header::X_CONTENT_TYPE_OPTIONS,
            HeaderValue::from_static("nosniff"),
        );
        headers.insert(
            header::CONTENT_SECURITY_POLICY,
            HeaderValue::from_static("sandbox; default-src 'none'"),
        );
        headers.insert(header::ACCEPT_RANGES, HeaderValue::from_static("bytes"));
        for name in [header::CONTENT_RANGE, header::CONTENT_LENGTH] {
            if let Some(value) = result.headers().get(&name) {
                headers.insert(name, value.clone());
            }
        }
        Ok((status, headers, Body::from_stream(result.bytes_stream())).into_response())
    }
}

#[derive(sqlx::FromRow)]
pub(crate) struct StoredBinary {
    pub(crate) drive_file_id: String,
    pub(crate) storage_target: String,
    pub(crate) owner_id: u64,
    pub(crate) drive_account_id: Option<String>,
    pub(crate) name: String,
    pub(crate) mime: String,
    pub(crate) size: u64,
}

impl StoredBinary {
    pub(crate) async fn open(
        &self,
        state: &AppState,
        headers: &HeaderMap,
        inline: bool,
    ) -> AppResult<Response> {
        let storage = StorageSession::stored(
            state,
            &self.storage_target,
            self.owner_id,
            self.drive_account_id.as_deref(),
        )
        .await?;
        storage.stream(self, headers, inline).await
    }
}

pub(crate) fn previewable(mime: &str) -> bool {
    matches!(
        mime,
        "application/pdf"
            | "image/jpeg"
            | "image/png"
            | "image/gif"
            | "image/webp"
            | "audio/mpeg"
            | "audio/wav"
            | "audio/mp4"
            | "audio/ogg"
            | "video/mp4"
            | "video/webm"
            | "video/quicktime"
    )
}

#[derive(FromRow)]
struct ManagedObject {
    drive_file_id: String,
    storage_target: String,
    owner_id: u64,
    drive_account_id: Option<String>,
    mime: Option<String>,
    size: Option<u64>,
    status: String,
}

pub(crate) async fn managed_binary(
    conn: &mut MySqlConnection,
    key: &str,
    owner: u64,
    name: &str,
    mime: &str,
    size: u64,
) -> AppResult<Option<StoredBinary>> {
    managed_binary_on_disk(conn, "local", key, owner, name, mime, size).await
}

pub(crate) async fn managed_binary_on_disk(
    conn: &mut MySqlConnection,
    disk: &str,
    key: &str,
    owner: u64,
    name: &str,
    mime: &str,
    size: u64,
) -> AppResult<Option<StoredBinary>> {
    let object = sqlx::query_as::<_, ManagedObject>(
        "SELECT drive_file_id, storage_target, COALESCE(drive_owner_id, ?) AS owner_id,
                drive_account_id, mime_type AS mime, file_size AS size, status
         FROM drive_objects WHERE disk = ? AND key_hash = ? AND BINARY storage_key = BINARY ?",
    )
    .bind(owner)
    .bind(disk)
    .bind(hex::encode(Sha256::digest(key)))
    .bind(key)
    .fetch_optional(conn)
    .await?;
    let Some(object) = object else {
        return Ok(None);
    };
    if object.status != "ready" {
        return Err(missing_file());
    }
    Ok(Some(StoredBinary {
        drive_file_id: object.drive_file_id,
        storage_target: object.storage_target,
        owner_id: object.owner_id,
        drive_account_id: object.drive_account_id,
        name: name.to_owned(),
        mime: object.mime.unwrap_or_else(|| mime.to_owned()),
        size: object.size.unwrap_or(size),
    }))
}

fn valid_drive_id(value: &str) -> bool {
    !value.is_empty()
        && value.len() <= 255
        && value
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_'))
}

fn response_id(value: &Value) -> AppResult<String> {
    value["id"]
        .as_str()
        .filter(|id| valid_drive_id(id))
        .map(str::to_owned)
        .ok_or_else(remote_error)
}

async fn parse_id(response: reqwest::Response) -> AppResult<String> {
    let result: Value = response.json().await.map_err(|_| remote_error())?;
    response_id(&result)
}

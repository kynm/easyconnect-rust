use crate::app::AppState;
use crate::error::{AppError, AppResult};
use crate::security::audit::record_audit;
use crate::security::password::{hash_password, needs_rehash, verify_password};
use crate::shared::{ApiResponse, is_valid_public_id, new_public_id};
use axum::extract::{FromRequestParts, OptionalFromRequestParts, Path, Request, State};
use axum::http::header::{AUTHORIZATION, CACHE_CONTROL, COOKIE, SET_COOKIE, USER_AGENT};
use axum::http::request::Parts;
use axum::http::{HeaderMap, HeaderValue};
use axum::middleware::Next;
use axum::response::Response;
use axum::routing::{get, post};
use axum::{Extension, Json, Router};
use axum_extra::extract::cookie::{Cookie, CookieJar, SameSite};
use chrono::{Duration, Utc};
use rand::RngCore;
use serde::{Deserialize, Serialize};
use serde_json::json;
use sha2::{Digest, Sha256};
use sqlx::FromRow;
use std::sync::{Arc, Mutex};
use subtle::ConstantTimeEq;
use utoipa::ToSchema;
use validator::Validate;

pub mod security_profile;

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/api/v1/auth/login", post(login))
        .route("/api/v1/auth/register", post(register))
        .route("/api/v1/auth/logout", post(logout))
        .route("/api/v1/auth/session", get(session_info))
        .route("/api/v1/me", get(me))
        .route("/api/v1/workspaces", get(list_workspaces))
        .route(
            "/api/v1/workspaces/{public_id}/switch",
            post(switch_workspace),
        )
        .route("/api/v1/workspaces/{public_id}/role", post(switch_role))
        .merge(security_profile::security_router())
}

#[derive(Debug, Clone)]
pub struct AuthContext {
    pub user_id: u64,
    pub public_id: String,
    pub name: String,
    pub username: Option<String>,
    pub email: Option<String>,
    pub default_role: Option<String>,
    pub session_id: Option<String>,
    pub active_workspace_id: Option<u64>,
    pub active_workspace_public_id: Option<String>,
    pub active_workspace_role: Option<String>,
}

impl AuthContext {
    pub fn require_role(&self, expected: &str) -> AppResult<()> {
        let current = self
            .active_workspace_role
            .as_deref()
            .or(self.default_role.as_deref())
            .unwrap_or("");
        if !current.eq_ignore_ascii_case(expected) {
            return Err(AppError::Forbidden(format!(
                "Yêu cầu vai trò {expected} trong không gian làm việc hiện tại."
            )));
        }
        Ok(())
    }

    pub fn is_admin(&self) -> bool {
        matches!(
            self.default_role.as_deref(),
            Some("SUPER_ADMIN" | "ADMIN" | "FINANCE_ADMIN" | "SUPPORT_ADMIN" | "VIEWER")
        )
    }
}

#[derive(Debug, FromRow)]
struct UserRow {
    id: u64,
    public_id: String,
    name: String,
    username: Option<String>,
    email: Option<String>,
    password: Option<String>,
    default_role: Option<String>,
    status: String,
}

#[derive(Debug, FromRow)]
struct SessionRow {
    id: String,
    user_id: Option<u64>,
    active_workspace_public_id: Option<String>,
    active_workspace_role: Option<String>,
    csrf_token: String,
    expires_at: chrono::NaiveDateTime,
    last_activity_at: chrono::NaiveDateTime,
}

const CSRF_HEADER: &str = "x-csrf-token";
const SESSION_SLIDE_INTERVAL_MINUTES: i64 = 5;

#[derive(Clone)]
pub struct SessionCsrf(String);

#[derive(Clone, Default)]
pub struct SessionCookieSlot(Arc<Mutex<Option<Cookie<'static>>>>);

/// Middleware that attaches a refreshed `Set-Cookie` header when an active session slides forward.
pub async fn session_sliding_middleware(mut req: Request, next: Next) -> Response {
    let slot = SessionCookieSlot::default();
    req.extensions_mut().insert(slot.clone());
    let mut res = next.run(req).await;
    if let Ok(mut guard) = slot.0.lock()
        && let Some(cookie) = guard.take()
        && let Ok(val) = HeaderValue::from_str(&cookie.encoded().to_string())
    {
        let cookie_prefix = format!("{}=", cookie.name());
        let already_set = res
            .headers()
            .get_all(SET_COOKIE)
            .iter()
            .filter_map(|v| v.to_str().ok())
            .any(|s| s.starts_with(&cookie_prefix));
        if !already_set {
            res.headers_mut().append(SET_COOKIE, val);
        }
    }
    res
}

/// Extract all 64-char hex session ID candidates matching `cookie_name` across all `Cookie` headers.
/// Prevents wildcard parent-domain cookies (e.g., legacy `.easycheck.io.vn` `easyconnect_session`)
/// from shadowing the host-only Rust session cookie when browsers send duplicate cookie names.
fn extract_session_candidates(headers: &HeaderMap, cookie_name: &str) -> Vec<String> {
    let mut candidates = Vec::new();
    for header_val in headers.get_all(COOKIE) {
        let Ok(raw) = header_val.to_str() else {
            continue;
        };
        for pair in raw.split(';') {
            let Some((raw_name, raw_value)) = pair.split_once('=') else {
                continue;
            };
            if raw_name.trim() != cookie_name {
                continue;
            }
            let value = raw_value.trim().trim_matches('"');
            if value.len() == 64 && value.bytes().all(|b| b.is_ascii_hexdigit()) {
                let candidate = value.to_string();
                if !candidates.contains(&candidate) {
                    candidates.push(candidate);
                }
            }
        }
    }
    candidates
}

impl FromRequestParts<AppState> for AuthContext {
    type Rejection = AppError;

    async fn from_request_parts(
        parts: &mut Parts,
        state: &AppState,
    ) -> Result<Self, Self::Rejection> {
        // 1. Check host-only server-side session cookie first (resilient to duplicate cookie names)
        let candidates =
            extract_session_candidates(&parts.headers, &state.config.session_cookie_name);
        for sid in candidates {
            if let Some(sess) = sqlx::query_as::<_, SessionRow>(
                "SELECT id, user_id, active_workspace_public_id, active_workspace_role, csrf_token, expires_at, last_activity_at
                 FROM ec_sessions WHERE id = ? AND expires_at > UTC_TIMESTAMP() LIMIT 1",
            )
            .bind(&sid)
            .fetch_optional(&state.db)
            .await?
                && let Some(uid) = sess.user_id
            {
                if !parts.method.is_safe()
                    && !parts.headers.get(CSRF_HEADER).is_some_and(|header| {
                        bool::from(header.as_bytes().ct_eq(sess.csrf_token.as_bytes()))
                    })
                {
                    return Err(AppError::InvalidCsrf);
                }

                // Sliding session refresh (throttled to every 5 minutes, never shortens remember-me)
                let now = Utc::now().naive_utc();
                if parts.uri.path() != "/api/v1/auth/logout"
                    && now - sess.last_activity_at
                        >= Duration::minutes(SESSION_SLIDE_INTERVAL_MINUTES)
                {
                    let sliding_expires =
                        now + Duration::minutes(state.config.session_lifetime_minutes);
                    let new_expires_at = sess.expires_at.max(sliding_expires);
                    let _ = sqlx::query(
                        "UPDATE ec_sessions SET last_activity_at = ?, expires_at = ? WHERE id = ?",
                    )
                    .bind(now)
                    .bind(new_expires_at)
                    .bind(&sess.id)
                    .execute(&state.db)
                    .await;

                    if let Some(slot) = parts.extensions.get::<SessionCookieSlot>()
                        && let Ok(mut guard) = slot.0.lock()
                    {
                        let remaining_minutes = (new_expires_at - now)
                            .num_minutes()
                            .max(state.config.session_lifetime_minutes);
                        *guard = Some(build_session_cookie(
                            state,
                            sess.id.clone(),
                            remaining_minutes,
                        ));
                    }
                }

                parts.extensions.insert(SessionCsrf(sess.csrf_token));
                return build_auth_context(
                    state,
                    uid,
                    Some(sess.id),
                    sess.active_workspace_public_id,
                    sess.active_workspace_role,
                )
                .await;
            }
        }

        // 2. Fallback to Sanctum-compatible Bearer token (`{id}|{plain}` -> SHA-256 in personal_access_tokens)
        if let Some(auth_hdr) = parts
            .headers
            .get(AUTHORIZATION)
            .and_then(|v| v.to_str().ok())
            && let Some(raw_token) = auth_hdr.strip_prefix("Bearer ").map(str::trim)
        {
            let plain = raw_token
                .split_once('|')
                .map(|(_, t)| t)
                .unwrap_or(raw_token);
            let hashed = hex::encode(Sha256::digest(plain.as_bytes()));

            #[derive(FromRow)]
            struct PatRow {
                tokenable_id: u64,
                active_workspace: Option<String>,
                active_workspace_role: Option<String>,
            }

            if let Some(pat) = sqlx::query_as::<_, PatRow>(
                "SELECT tokenable_id, active_workspace, active_workspace_role
                 FROM personal_access_tokens
                 WHERE token = ? AND (expires_at IS NULL OR expires_at > NOW()) LIMIT 1",
            )
            .bind(&hashed)
            .fetch_optional(&state.db)
            .await?
            {
                return build_auth_context(
                    state,
                    pat.tokenable_id,
                    None,
                    pat.active_workspace,
                    pat.active_workspace_role,
                )
                .await;
            }
        }

        Err(AppError::Unauthenticated)
    }
}

impl OptionalFromRequestParts<AppState> for AuthContext {
    type Rejection = AppError;

    async fn from_request_parts(
        parts: &mut Parts,
        state: &AppState,
    ) -> Result<Option<Self>, Self::Rejection> {
        match <Self as FromRequestParts<AppState>>::from_request_parts(parts, state).await {
            Ok(ctx) => Ok(Some(ctx)),
            Err(AppError::Unauthenticated) => Ok(None),
            Err(err) => Err(err),
        }
    }
}

async fn build_auth_context(
    state: &AppState,
    user_id: u64,
    session_id: Option<String>,
    active_ws_pub: Option<String>,
    active_ws_role: Option<String>,
) -> AppResult<AuthContext> {
    let user = sqlx::query_as::<_, UserRow>(
        "SELECT id, public_id, name, username, email, password, default_role, status
         FROM users WHERE id = ? LIMIT 1",
    )
    .bind(user_id)
    .fetch_optional(&state.db)
    .await?
    .ok_or(AppError::Unauthenticated)?;

    if !user.status.eq_ignore_ascii_case("ACTIVE") {
        return Err(AppError::Forbidden(
            "Tài khoản của bạn đã bị tạm khóa.".to_string(),
        ));
    }

    // Resolve active workspace strictly from DB membership (EC-WORKSPACE-001: session never grants authority)
    #[derive(FromRow)]
    struct WsResolveRow {
        workspace_id: u64,
        workspace_public_id: String,
        role: String,
    }

    let resolved: Option<WsResolveRow> = if let Some(ref ws_pub) = active_ws_pub {
        sqlx::query_as::<_, WsResolveRow>(
            "SELECT w.id AS workspace_id, w.public_id AS workspace_public_id, wmr.role
             FROM workspaces w
             JOIN workspace_members wm ON wm.workspace_id = w.id AND wm.user_id = ? AND wm.status = 'ACTIVE'
             JOIN workspace_member_roles wmr ON wmr.workspace_member_id = wm.id AND wmr.status = 'ACTIVE'
             WHERE w.public_id = ? AND w.status = 'ACTIVE'
             ORDER BY (LOWER(wmr.role) = LOWER(COALESCE(?, ''))) DESC, wmr.id ASC
             LIMIT 1",
        )
        .bind(user.id)
        .bind(ws_pub)
        .bind(active_ws_role.as_deref())
        .fetch_optional(&state.db)
        .await?
    } else {
        sqlx::query_as::<_, WsResolveRow>(
            "SELECT w.id AS workspace_id, w.public_id AS workspace_public_id, wmr.role
             FROM workspaces w
             JOIN workspace_members wm ON wm.workspace_id = w.id AND wm.user_id = ? AND wm.status = 'ACTIVE'
             JOIN workspace_member_roles wmr ON wmr.workspace_member_id = wm.id AND wmr.status = 'ACTIVE'
             WHERE w.status = 'ACTIVE'
             ORDER BY (LOWER(wmr.role) = LOWER(COALESCE(?, ''))) DESC, w.id ASC
             LIMIT 1",
        )
        .bind(user.id)
        .bind(user.default_role.as_deref())
        .fetch_optional(&state.db)
        .await?
    };

    let (active_workspace_id, active_workspace_public_id, active_workspace_role) = match resolved {
        Some(r) => (
            Some(r.workspace_id),
            Some(r.workspace_public_id),
            Some(r.role.to_ascii_lowercase()),
        ),
        None => (
            None,
            None,
            user.default_role.as_deref().map(str::to_ascii_lowercase),
        ),
    };

    Ok(AuthContext {
        user_id: user.id,
        public_id: user.public_id,
        name: user.name,
        username: user.username,
        email: user.email,
        default_role: user.default_role,
        session_id,
        active_workspace_id,
        active_workspace_public_id,
        active_workspace_role,
    })
}

#[derive(Debug, Deserialize, Validate, ToSchema)]
pub struct LoginRequest {
    #[validate(length(min = 3, max = 191))]
    pub identifier: String,
    #[validate(length(min = 1, max = 128))]
    pub password: String,
    #[serde(default)]
    pub remember: bool,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct AuthUserDto {
    pub public_id: String,
    pub name: String,
    pub username: Option<String>,
    pub email: Option<String>,
    pub default_role: Option<String>,
    pub active_workspace_public_id: Option<String>,
    pub active_workspace_role: Option<String>,
    pub is_admin: bool,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct LoginResponse {
    pub user: AuthUserDto,
    pub csrf_token: String,
}

fn generate_hex_32() -> String {
    let mut bytes = [0u8; 32];
    rand::rngs::OsRng.fill_bytes(&mut bytes);
    hex::encode(bytes)
}

fn login_session_minutes(state: &AppState, remember: bool) -> i64 {
    if remember {
        30 * 24 * 60
    } else {
        state.config.session_lifetime_minutes
    }
}

fn build_session_cookie(state: &AppState, sid: String, lifetime_minutes: i64) -> Cookie<'static> {
    let mut cookie = Cookie::new(state.config.session_cookie_name.clone(), sid);
    cookie.set_http_only(true);
    cookie.set_secure(state.config.session_cookie_secure);
    cookie.set_same_site(SameSite::Lax);
    cookie.set_path("/");
    // Host-only cookie (Domain intentionally omitted — fixes SEC-GAP-02 shared .easycheck.io.vn cookie)
    cookie.set_max_age(time::Duration::minutes(lifetime_minutes));
    cookie
}

#[utoipa::path(
    post,
    path = "/api/v1/auth/login",
    request_body = LoginRequest,
    responses((status = 200, body = ApiResponse<LoginResponse>))
)]
pub async fn login(
    State(state): State<AppState>,
    jar: CookieJar,
    headers: axum::http::HeaderMap,
    Json(payload): Json<LoginRequest>,
) -> AppResult<(CookieJar, Json<ApiResponse<LoginResponse>>)> {
    payload
        .validate()
        .map_err(|e| AppError::Validation(e.to_string()))?;

    let ident = payload.identifier.trim().to_ascii_lowercase();
    let user = sqlx::query_as::<_, UserRow>(
        "SELECT id, public_id, name, username, email, password, default_role, status
         FROM users
         WHERE LOWER(username) = ? OR (email IS NOT NULL AND LOWER(email) = ?)
         LIMIT 1",
    )
    .bind(&ident)
    .bind(&ident)
    .fetch_optional(&state.db)
    .await?;

    let Some(user) = user else {
        return Err(AppError::Validation(
            "Tên đăng nhập/Email hoặc mật khẩu không đúng.".to_string(),
        ));
    };

    if !user.status.eq_ignore_ascii_case("ACTIVE") {
        return Err(AppError::Forbidden(
            "Tài khoản đã bị vô hiệu hóa.".to_string(),
        ));
    }

    let stored_hash = user.password.as_deref().ok_or_else(|| {
        AppError::Validation(
            "Tài khoản này chưa thiết lập mật khẩu. Vui lòng đăng nhập bằng Google.".to_string(),
        )
    })?;

    // Verify password on blocking threadpool (CPU-intensive Bcrypt/Argon2id)
    let plain = payload.password.clone();
    let hash_owned = stored_hash.to_string();
    let valid = tokio::task::spawn_blocking(move || verify_password(&plain, &hash_owned))
        .await
        .map_err(|e| AppError::Internal(e.into()))?;

    if !valid {
        return Err(AppError::Validation(
            "Tên đăng nhập/Email hoặc mật khẩu không đúng.".to_string(),
        ));
    }

    // Transparently upgrade legacy PHP Bcrypt `$2y$` to Argon2id
    if needs_rehash(stored_hash) {
        let plain_rehash = payload.password;
        if let Ok(Ok(new_hash)) =
            tokio::task::spawn_blocking(move || hash_password(&plain_rehash)).await
        {
            let _ = sqlx::query("UPDATE users SET password = ?, updated_at = NOW() WHERE id = ?")
                .bind(&new_hash)
                .bind(user.id)
                .execute(&state.db)
                .await;
        }
    }

    let _ = sqlx::query("UPDATE users SET last_login_at = NOW() WHERE id = ?")
        .bind(user.id)
        .execute(&state.db)
        .await;

    // Always issue a fresh rotated session ID (prevents session fixation)
    let sid = generate_hex_32();
    let csrf_token = generate_hex_32();
    let now = Utc::now().naive_utc();
    let lifetime_minutes = login_session_minutes(&state, payload.remember);
    let expires_at = now + Duration::minutes(lifetime_minutes);
    let ua = headers
        .get(USER_AGENT)
        .and_then(|v| v.to_str().ok())
        .map(|s| s.chars().take(500).collect::<String>());

    let auth_ctx = build_auth_context(&state, user.id, Some(sid.clone()), None, None).await?;

    sqlx::query(
        "INSERT INTO ec_sessions (id, user_id, active_workspace_public_id, active_workspace_role, csrf_token, user_agent, expires_at, last_activity_at, created_at)
         VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?)",
    )
    .bind(&sid)
    .bind(user.id)
    .bind(&auth_ctx.active_workspace_public_id)
    .bind(&auth_ctx.active_workspace_role)
    .bind(&csrf_token)
    .bind(ua.as_deref())
    .bind(expires_at)
    .bind(now)
    .bind(now)
    .execute(&state.db)
    .await?;

    record_audit(
        &state.db,
        Some(user.id),
        "USER_LOGIN_RUST",
        Some("User"),
        Some(user.id),
        json!({ "method": "password", "workspace_role": auth_ctx.active_workspace_role }),
        None,
        ua.as_deref(),
    )
    .await;

    let cookie = build_session_cookie(&state, sid, lifetime_minutes);
    let dto = to_user_dto(&auth_ctx);
    Ok((
        jar.add(cookie),
        Json(ApiResponse::ok(LoginResponse {
            user: dto,
            csrf_token,
        })),
    ))
}

#[derive(Debug, Deserialize, Validate, ToSchema)]
pub struct RegisterRequest {
    #[validate(length(min = 2, max = 120))]
    pub name: String,
    #[validate(length(min = 4, max = 30))]
    pub username: String,
    pub email: Option<String>,
    #[validate(length(min = 8, max = 128))]
    pub password: String,
    /// "TEACHER" or "STUDENT"
    pub role: String,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct RegisterResponse {
    pub user: AuthUserDto,
    pub csrf_token: String,
    /// One-time 192-bit offline recovery code (shown once, stored hashed only)
    pub recovery_code: String,
}

#[utoipa::path(
    post,
    path = "/api/v1/auth/register",
    request_body = RegisterRequest,
    responses((status = 200, body = ApiResponse<RegisterResponse>))
)]
pub async fn register(
    State(state): State<AppState>,
    jar: CookieJar,
    Json(payload): Json<RegisterRequest>,
) -> AppResult<(CookieJar, Json<ApiResponse<RegisterResponse>>)> {
    payload
        .validate()
        .map_err(|e| AppError::Validation(e.to_string()))?;

    let role_upper = payload.role.trim().to_ascii_uppercase();
    if role_upper != "TEACHER" && role_upper != "STUDENT" {
        return Err(AppError::Validation(
            "Vai trò hợp lệ chỉ là TEACHER hoặc STUDENT.".to_string(),
        ));
    }

    let username = payload.username.trim().to_ascii_lowercase();
    if !username
        .chars()
        .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_' || c == '.')
    {
        return Err(AppError::Validation(
            "Tên đăng nhập chỉ được chứa chữ thường, số, dấu chấm hoặc gạch dưới.".to_string(),
        ));
    }

    let email = payload
        .email
        .as_deref()
        .map(|e| e.trim().to_ascii_lowercase())
        .filter(|e| !e.is_empty());

    let plain_pw = payload.password.clone();
    let password_hash = tokio::task::spawn_blocking(move || hash_password(&plain_pw))
        .await
        .map_err(|e| AppError::Internal(e.into()))?
        .map_err(AppError::Internal)?;

    // Generate 192-bit single-use offline recovery code (EC-AUTH-004)
    let mut rec_bytes = [0u8; 24];
    rand::rngs::OsRng.fill_bytes(&mut rec_bytes);
    let recovery_code = hex::encode(rec_bytes).to_ascii_uppercase();
    let recovery_code_hash = hex::encode(Sha256::digest(recovery_code.as_bytes()));

    let mut tx = state.db.begin().await?;

    let exists: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM users WHERE LOWER(username) = ? OR (? IS NOT NULL AND LOWER(email) = ?)",
    )
    .bind(&username)
    .bind(email.as_deref())
    .bind(email.as_deref())
    .fetch_one(&mut *tx)
    .await?;

    if exists > 0 {
        return Err(AppError::Conflict(
            "Tên đăng nhập hoặc email đã được sử dụng.".to_string(),
        ));
    }

    let user_pub = new_public_id();
    let user_res = sqlx::query(
        "INSERT INTO users (public_id, name, username, email, password, default_role, status, onboarding_completed_at, recovery_code_hash, created_at, updated_at)
         VALUES (?, ?, ?, ?, ?, ?, 'ACTIVE', NOW(), ?, NOW(), NOW())",
    )
    .bind(&user_pub)
    .bind(payload.name.trim())
    .bind(&username)
    .bind(email.as_deref())
    .bind(&password_hash)
    .bind(&role_upper)
    .bind(&recovery_code_hash)
    .execute(&mut *tx)
    .await?;
    let user_id = user_res.last_insert_id();

    // Provision personal workspace + membership + role
    let ws_pub = new_public_id();
    let ws_res = sqlx::query(
        "INSERT INTO workspaces (public_id, name, status, legacy_owner_id, created_at, updated_at)
         VALUES (?, ?, 'ACTIVE', ?, NOW(), NOW())",
    )
    .bind(&ws_pub)
    .bind(format!("Không gian của {}", payload.name.trim()))
    .bind(user_id)
    .execute(&mut *tx)
    .await?;
    let ws_id = ws_res.last_insert_id();

    let wm_pub = new_public_id();
    let wm_res = sqlx::query(
        "INSERT INTO workspace_members (public_id, user_id, workspace_id, status, created_at, updated_at)
         VALUES (?, ?, ?, 'ACTIVE', NOW(), NOW())",
    )
    .bind(&wm_pub)
    .bind(user_id)
    .bind(ws_id)
    .execute(&mut *tx)
    .await?;
    let wm_id = wm_res.last_insert_id();

    let wmr_pub = new_public_id();
    sqlx::query(
        "INSERT INTO workspace_member_roles (public_id, workspace_member_id, role, profile_user_id, status, created_at, updated_at)
         VALUES (?, ?, ?, ?, 'ACTIVE', NOW(), NOW())",
    )
    .bind(&wmr_pub)
    .bind(wm_id)
    .bind(&role_upper)
    .bind(user_id)
    .execute(&mut *tx)
    .await?;

    // EC-AUTH-003: Automatically activate default FREE package for new TEACHER accounts
    if role_upper == "TEACHER" {
        if let Some(free_pkg_id) = sqlx::query_scalar::<_, u64>(
            "SELECT id FROM easyconnect_packages WHERE UPPER(code) = 'FREE' LIMIT 1",
        )
        .fetch_optional(&mut *tx)
        .await?
        {
            sqlx::query(
                "INSERT INTO easyconnect_subscriptions (user_id, package_id, status, starts_at, expires_at, created_at, updated_at)
                 VALUES (?, ?, 'ACTIVE', NOW(), NULL, NOW(), NOW())",
            )
            .bind(user_id)
            .bind(free_pkg_id)
            .execute(&mut *tx)
            .await?;
        }

        sqlx::query(
            "INSERT INTO teacher_usages (user_id, active_classes_count, total_classes_count, storage_used_bytes, created_at, updated_at)
             VALUES (?, 0, 0, 0, NOW(), NOW())",
        )
        .bind(user_id)
        .execute(&mut *tx)
        .await?;
    }

    let sid = generate_hex_32();
    let csrf_token = generate_hex_32();
    let now = Utc::now().naive_utc();
    let expires_at = now + Duration::minutes(state.config.session_lifetime_minutes);

    sqlx::query(
        "INSERT INTO ec_sessions (id, user_id, active_workspace_public_id, active_workspace_role, csrf_token, expires_at, last_activity_at, created_at)
         VALUES (?, ?, ?, ?, ?, ?, ?, ?)",
    )
    .bind(&sid)
    .bind(user_id)
    .bind(&ws_pub)
    .bind(role_upper.to_ascii_lowercase())
    .bind(&csrf_token)
    .bind(expires_at)
    .bind(now)
    .bind(now)
    .execute(&mut *tx)
    .await?;

    tx.commit().await?;

    record_audit(
        &state.db,
        Some(user_id),
        "USER_REGISTER_RUST",
        Some("User"),
        Some(user_id),
        json!({ "role": role_upper }),
        None,
        None,
    )
    .await;

    let auth_ctx = AuthContext {
        user_id,
        public_id: user_pub,
        name: payload.name.trim().to_string(),
        username: Some(username),
        email,
        default_role: Some(role_upper.clone()),
        session_id: Some(sid.clone()),
        active_workspace_id: Some(ws_id),
        active_workspace_public_id: Some(ws_pub),
        active_workspace_role: Some(role_upper.to_ascii_lowercase()),
    };

    let cookie = build_session_cookie(&state, sid, state.config.session_lifetime_minutes);
    Ok((
        jar.add(cookie),
        Json(ApiResponse::ok(RegisterResponse {
            user: to_user_dto(&auth_ctx),
            csrf_token,
            recovery_code,
        })),
    ))
}

#[utoipa::path(post, path = "/api/v1/auth/logout", responses((status = 200)))]
pub async fn logout(
    State(state): State<AppState>,
    jar: CookieJar,
    auth: AuthContext,
) -> AppResult<(CookieJar, Json<ApiResponse<serde_json::Value>>)> {
    if let Some(sid) = auth.session_id {
        sqlx::query("DELETE FROM ec_sessions WHERE id = ?")
            .bind(sid)
            .execute(&state.db)
            .await?;
    }
    let mut removal = Cookie::from(state.config.session_cookie_name.clone());
    removal.set_path("/");
    Ok((
        jar.remove(removal),
        Json(ApiResponse::ok(json!({ "logged_out": true }))),
    ))
}

#[utoipa::path(get, path = "/api/v1/auth/session", responses((status = 200, body = ApiResponse<AuthUserDto>)))]
pub async fn session_info(
    auth: AuthContext,
    csrf: Option<Extension<SessionCsrf>>,
) -> (HeaderMap, Json<ApiResponse<AuthUserDto>>) {
    let mut headers = HeaderMap::new();
    headers.insert(CACHE_CONTROL, HeaderValue::from_static("private, no-store"));
    if let Some(Extension(SessionCsrf(token))) = csrf
        && let Ok(token) = HeaderValue::from_str(&token)
    {
        headers.insert(CSRF_HEADER, token);
    }
    (headers, Json(ApiResponse::ok(to_user_dto(&auth))))
}

#[utoipa::path(get, path = "/api/v1/me", responses((status = 200, body = ApiResponse<AuthUserDto>)))]
pub async fn me(auth: AuthContext) -> Json<ApiResponse<AuthUserDto>> {
    Json(ApiResponse::ok(to_user_dto(&auth)))
}

#[derive(Debug, Serialize, FromRow, ToSchema)]
pub struct WorkspaceDto {
    pub public_id: String,
    pub name: String,
    pub role: String,
}

#[utoipa::path(get, path = "/api/v1/workspaces", responses((status = 200, body = ApiResponse<Vec<WorkspaceDto>>)))]
pub async fn list_workspaces(
    State(state): State<AppState>,
    auth: AuthContext,
) -> AppResult<Json<ApiResponse<Vec<WorkspaceDto>>>> {
    let rows = sqlx::query_as::<_, WorkspaceDto>(
        "SELECT w.public_id, w.name, LOWER(wmr.role) AS role
         FROM workspaces w
         JOIN workspace_members wm ON wm.workspace_id = w.id AND wm.user_id = ? AND wm.status = 'ACTIVE'
         JOIN workspace_member_roles wmr ON wmr.workspace_member_id = wm.id AND wmr.status = 'ACTIVE'
         WHERE w.status = 'ACTIVE'
         ORDER BY w.id ASC, wmr.id ASC",
    )
    .bind(auth.user_id)
    .fetch_all(&state.db)
    .await?;

    Ok(Json(ApiResponse::ok(rows)))
}

pub async fn switch_workspace(
    State(state): State<AppState>,
    auth: AuthContext,
    Path(public_id): Path<String>,
) -> AppResult<Json<ApiResponse<AuthUserDto>>> {
    if !is_valid_public_id(&public_id) {
        return Err(AppError::Validation("public_id không hợp lệ.".to_string()));
    }

    let role: Option<String> = sqlx::query_scalar(
        "SELECT LOWER(wmr.role)
         FROM workspaces w
         JOIN workspace_members wm ON wm.workspace_id = w.id AND wm.user_id = ? AND wm.status = 'ACTIVE'
         JOIN workspace_member_roles wmr ON wmr.workspace_member_id = wm.id AND wmr.status = 'ACTIVE'
         WHERE w.public_id = ? AND w.status = 'ACTIVE'
         LIMIT 1",
    )
    .bind(auth.user_id)
    .bind(&public_id)
    .fetch_optional(&state.db)
    .await?;

    let role = role.ok_or_else(|| {
        AppError::Forbidden("Bạn không có quyền truy cập không gian làm việc này.".to_string())
    })?;

    if let Some(ref sid) = auth.session_id {
        sqlx::query(
            "UPDATE ec_sessions SET active_workspace_public_id = ?, active_workspace_role = ?, last_activity_at = UTC_TIMESTAMP()
             WHERE id = ?",
        )
        .bind(&public_id)
        .bind(&role)
        .bind(sid)
        .execute(&state.db)
        .await?;
    }

    let updated = build_auth_context(
        &state,
        auth.user_id,
        auth.session_id,
        Some(public_id),
        Some(role),
    )
    .await?;
    Ok(Json(ApiResponse::ok(to_user_dto(&updated))))
}

#[derive(Debug, Deserialize)]
pub struct SwitchRoleRequest {
    pub role: String,
}

pub async fn switch_role(
    State(state): State<AppState>,
    auth: AuthContext,
    Path(public_id): Path<String>,
    Json(payload): Json<SwitchRoleRequest>,
) -> AppResult<Json<ApiResponse<AuthUserDto>>> {
    if !is_valid_public_id(&public_id) {
        return Err(AppError::Validation("public_id không hợp lệ.".to_string()));
    }
    let target_role = payload.role.trim().to_ascii_lowercase();
    let granted: i64 = sqlx::query_scalar(
        "SELECT COUNT(*)
         FROM workspaces w
         JOIN workspace_members wm ON wm.workspace_id = w.id AND wm.user_id = ? AND wm.status = 'ACTIVE'
         JOIN workspace_member_roles wmr ON wmr.workspace_member_id = wm.id AND wmr.status = 'ACTIVE'
         WHERE w.public_id = ? AND w.status = 'ACTIVE' AND LOWER(wmr.role) = ?",
    )
    .bind(auth.user_id)
    .bind(&public_id)
    .bind(&target_role)
    .fetch_one(&state.db)
    .await?;

    if granted == 0 {
        return Err(AppError::Forbidden(
            "Bạn chưa được cấp vai trò này trong không gian làm việc.".to_string(),
        ));
    }

    if let Some(ref sid) = auth.session_id {
        sqlx::query(
            "UPDATE ec_sessions SET active_workspace_public_id = ?, active_workspace_role = ?, last_activity_at = UTC_TIMESTAMP()
             WHERE id = ?",
        )
        .bind(&public_id)
        .bind(&target_role)
        .bind(sid)
        .execute(&state.db)
        .await?;
    }

    let updated = build_auth_context(
        &state,
        auth.user_id,
        auth.session_id,
        Some(public_id),
        Some(target_role),
    )
    .await?;
    Ok(Json(ApiResponse::ok(to_user_dto(&updated))))
}

fn to_user_dto(auth: &AuthContext) -> AuthUserDto {
    AuthUserDto {
        public_id: auth.public_id.clone(),
        name: auth.name.clone(),
        username: auth.username.clone(),
        email: auth.email.clone(),
        default_role: auth.default_role.clone(),
        active_workspace_public_id: auth.active_workspace_public_id.clone(),
        active_workspace_role: auth.active_workspace_role.clone(),
        is_admin: auth.is_admin(),
    }
}

pub(crate) fn issue_recovery_code() -> (String, String) {
    let mut rec_bytes = [0u8; 24];
    rand::rngs::OsRng.fill_bytes(&mut rec_bytes);
    let plain = hex::encode(rec_bytes).to_ascii_uppercase();
    let hash = hex::encode(Sha256::digest(plain.as_bytes()));
    (plain, hash)
}

pub(crate) async fn create_session_and_cookie(
    state: &AppState,
    user_id: u64,
    ua: Option<&str>,
    remember: bool,
) -> AppResult<(Cookie<'static>, LoginResponse)> {
    let sid = generate_hex_32();
    let csrf_token = generate_hex_32();
    let now = Utc::now().naive_utc();
    let lifetime_minutes = login_session_minutes(state, remember);
    let expires_at = now + Duration::minutes(lifetime_minutes);
    let auth_ctx = build_auth_context(state, user_id, Some(sid.clone()), None, None).await?;

    sqlx::query(
        "INSERT INTO ec_sessions (id, user_id, active_workspace_public_id, active_workspace_role, csrf_token, user_agent, expires_at, last_activity_at, created_at)
         VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?)",
    )
    .bind(&sid)
    .bind(user_id)
    .bind(&auth_ctx.active_workspace_public_id)
    .bind(&auth_ctx.active_workspace_role)
    .bind(&csrf_token)
    .bind(ua)
    .bind(expires_at)
    .bind(now)
    .bind(now)
    .execute(&state.db)
    .await?;

    sqlx::query("UPDATE users SET last_login_at = NOW(), updated_at = NOW() WHERE id = ?")
        .bind(user_id)
        .execute(&state.db)
        .await?;

    let cookie = build_session_cookie(state, sid, lifetime_minutes);
    let dto = to_user_dto(&auth_ctx);
    Ok((
        cookie,
        LoginResponse {
            user: dto,
            csrf_token,
        },
    ))
}

pub(crate) async fn new_session_owner(
    state: &AppState,
    user_id: u64,
    session_id: Option<String>,
    ws_pub: Option<String>,
    ws_role: Option<String>,
) -> AppResult<((), AuthUserDto)> {
    let updated = build_auth_context(state, user_id, session_id, ws_pub, ws_role).await?;
    Ok(((), to_user_dto(&updated)))
}

#[cfg(test)]
mod tests {
    use super::extract_session_candidates;
    use axum::http::header::COOKIE;
    use axum::http::{HeaderMap, HeaderValue};

    #[test]
    fn extract_session_candidates_ignores_legacy_wildcard_cookie_in_either_order()
    -> Result<(), axum::http::header::InvalidHeaderValue> {
        let rust_sid = "a".repeat(64);
        let laravel_cookie = "eyJpdiI6IkxhcmF2ZWxMZWdhY3lDb29raWVPbkRvdEVhc3ljaGVjayJ9";

        let mut headers = HeaderMap::new();
        headers.insert(
            COOKIE,
            HeaderValue::from_str(&format!(
                "easyconnect_session={rust_sid}; easyconnect_session={laravel_cookie}"
            ))?,
        );
        assert_eq!(
            extract_session_candidates(&headers, "easyconnect_session"),
            vec![rust_sid.clone()]
        );

        let mut reversed = HeaderMap::new();
        reversed.insert(
            COOKIE,
            HeaderValue::from_str(&format!(
                "XSRF-TOKEN=abc; easyconnect_session={laravel_cookie}; easyconnect_session={rust_sid}"
            ))?,
        );
        assert_eq!(
            extract_session_candidates(&reversed, "easyconnect_session"),
            vec![rust_sid.clone()]
        );

        let mut multi_header = HeaderMap::new();
        multi_header.append(
            COOKIE,
            HeaderValue::from_str(&format!("easyconnect_session={rust_sid}"))?,
        );
        multi_header.append(
            COOKIE,
            HeaderValue::from_str(&format!("easyconnect_session={laravel_cookie}"))?,
        );
        assert_eq!(
            extract_session_candidates(&multi_header, "easyconnect_session"),
            vec![rust_sid]
        );
        Ok(())
    }
}

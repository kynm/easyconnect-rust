use crate::app::AppState;
use crate::error::{AppError, AppResult};
use crate::modules::auth::AuthContext;
use crate::shared::ApiResponse;
use axum::extract::State;
use axum::routing::get;
use axum::{Json, Router};
use serde::Serialize;
use sqlx::FromRow;
use utoipa::ToSchema;

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/api/v1/admin/dashboard", get(admin_dashboard))
        .route("/api/v1/admin/teachers", get(list_teachers))
        .route("/api/v1/admin/tenants", get(list_tenants))
        .route("/api/v1/admin/audit-logs", get(list_audit_logs))
        .route("/api/v1/admin/deployments", get(list_deployments))
}

fn require_admin(auth: &AuthContext) -> AppResult<()> {
    if !auth.is_admin() {
        return Err(AppError::Forbidden(
            "Chỉ quản trị viên hệ thống mới có quyền truy cập.".to_string(),
        ));
    }
    Ok(())
}

#[derive(Debug, Serialize, ToSchema)]
pub struct AdminDashboardDto {
    pub total_users: i64,
    pub total_teachers: i64,
    pub total_students: i64,
    pub active_classes: i64,
    pub total_quizzes: i64,
    pub active_tenant_domains: i64,
}

#[utoipa::path(get, path = "/api/v1/admin/dashboard", responses((status = 200, body = ApiResponse<AdminDashboardDto>)))]
pub async fn admin_dashboard(
    State(state): State<AppState>,
    auth: AuthContext,
) -> AppResult<Json<ApiResponse<AdminDashboardDto>>> {
    require_admin(&auth)?;

    let total_users: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM users")
        .fetch_one(&state.db)
        .await?;
    let total_teachers: i64 =
        sqlx::query_scalar("SELECT COUNT(*) FROM users WHERE default_role = 'TEACHER'")
            .fetch_one(&state.db)
            .await?;
    let total_students: i64 =
        sqlx::query_scalar("SELECT COUNT(*) FROM users WHERE default_role = 'STUDENT'")
            .fetch_one(&state.db)
            .await?;
    let active_classes: i64 =
        sqlx::query_scalar("SELECT COUNT(*) FROM classes WHERE status = 'ACTIVE'")
            .fetch_one(&state.db)
            .await?;
    let total_quizzes: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM quizzes")
        .fetch_one(&state.db)
        .await?;
    let active_tenant_domains: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM tenant_domains WHERE connection_status = 'ACTIVE'",
    )
    .fetch_one(&state.db)
    .await?;

    Ok(Json(ApiResponse::ok(AdminDashboardDto {
        total_users,
        total_teachers,
        total_students,
        active_classes,
        total_quizzes,
        active_tenant_domains,
    })))
}

#[derive(Debug, Serialize, FromRow, ToSchema)]
pub struct AdminTeacherDto {
    pub public_id: String,
    pub name: String,
    pub username: Option<String>,
    pub email: Option<String>,
    pub status: String,
    pub last_login_at: Option<chrono::DateTime<chrono::Utc>>,
}

#[utoipa::path(get, path = "/api/v1/admin/teachers", responses((status = 200, body = ApiResponse<Vec<AdminTeacherDto>>)))]
pub async fn list_teachers(
    State(state): State<AppState>,
    auth: AuthContext,
) -> AppResult<Json<ApiResponse<Vec<AdminTeacherDto>>>> {
    require_admin(&auth)?;
    let rows = sqlx::query_as::<_, AdminTeacherDto>(
        "SELECT public_id, name, username, email, status, last_login_at
         FROM users WHERE default_role = 'TEACHER' ORDER BY created_at DESC LIMIT 100",
    )
    .fetch_all(&state.db)
    .await?;
    Ok(Json(ApiResponse::ok(rows)))
}

#[derive(Debug, Serialize, FromRow, ToSchema)]
pub struct AdminTenantDto {
    pub public_id: String,
    pub name: String,
    pub slug: String,
    pub status: String,
    pub max_custom_domains: u32,
}

#[utoipa::path(get, path = "/api/v1/admin/tenants", responses((status = 200, body = ApiResponse<Vec<AdminTenantDto>>)))]
pub async fn list_tenants(
    State(state): State<AppState>,
    auth: AuthContext,
) -> AppResult<Json<ApiResponse<Vec<AdminTenantDto>>>> {
    require_admin(&auth)?;
    let rows = sqlx::query_as::<_, AdminTenantDto>(
        "SELECT public_id, name, slug, status, max_custom_domains
         FROM tenants ORDER BY created_at DESC LIMIT 100",
    )
    .fetch_all(&state.db)
    .await?;
    Ok(Json(ApiResponse::ok(rows)))
}

#[derive(Debug, Serialize, FromRow, ToSchema)]
pub struct AuditLogDto {
    pub action: String,
    pub auditable_type: Option<String>,
    #[schema(value_type = Option<serde_json::Value>)]
    pub payload: Option<sqlx::types::Json<serde_json::Value>>,
    pub created_at: chrono::DateTime<chrono::Utc>,
}

#[utoipa::path(get, path = "/api/v1/admin/audit-logs", responses((status = 200, body = ApiResponse<Vec<AuditLogDto>>)))]
pub async fn list_audit_logs(
    State(state): State<AppState>,
    auth: AuthContext,
) -> AppResult<Json<ApiResponse<Vec<AuditLogDto>>>> {
    require_admin(&auth)?;
    let rows = sqlx::query_as::<_, AuditLogDto>(
        "SELECT action, auditable_type, payload, created_at
         FROM audit_logs ORDER BY id DESC LIMIT 100",
    )
    .fetch_all(&state.db)
    .await?;
    Ok(Json(ApiResponse::ok(rows)))
}

#[derive(Debug, Serialize, FromRow, ToSchema)]
pub struct DeploymentHistoryDto {
    pub public_id: String,
    pub status: String,
    pub created_at: Option<chrono::DateTime<chrono::Utc>>,
}

/// G1 Decision #4: Read-only deployment history (replaces web PHP/Composer/Artisan shell execution).
#[utoipa::path(get, path = "/api/v1/admin/deployments", responses((status = 200, body = ApiResponse<Vec<DeploymentHistoryDto>>)))]
pub async fn list_deployments(
    State(state): State<AppState>,
    auth: AuthContext,
) -> AppResult<Json<ApiResponse<Vec<DeploymentHistoryDto>>>> {
    require_admin(&auth)?;
    let rows = sqlx::query_as::<_, DeploymentHistoryDto>(
        "SELECT public_id, status, created_at FROM deployments ORDER BY id DESC LIMIT 50",
    )
    .fetch_all(&state.db)
    .await?;
    Ok(Json(ApiResponse::ok(rows)))
}

use crate::app::AppState;
use crate::error::{AppError, AppResult};
use crate::modules::auth::AuthContext;
use crate::security::audit::record_audit;
use crate::shared::{ApiResponse, is_valid_public_id, new_public_id};
use axum::extract::{Path, State};
use axum::http::header::{CONTENT_DISPOSITION, CONTENT_TYPE};
use axum::http::{HeaderValue, StatusCode};
use axum::response::IntoResponse;
use axum::routing::{get, post};
use axum::{Json, Router};
use rust_decimal::Decimal;
use serde::Serialize;
use serde_json::json;
use sqlx::FromRow;
use utoipa::ToSchema;

pub mod admin_extra;

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/api/v1/admin/dashboard", get(admin_dashboard))
        .route("/api/v1/admin/teachers", get(list_teachers))
        .route("/api/v1/admin/tenants", get(list_tenants))
        .route("/api/v1/admin/audit-logs", get(list_audit_logs))
        .route("/api/v1/admin/deployments", get(list_deployments))
        .route(
            "/api/v1/admin/orders/{public_id}/approve",
            post(approve_order),
        )
        .route("/api/v1/admin/export/teachers", get(export_teachers_csv))
        .merge(admin_extra::extra_router())
}

fn require_admin(auth: &AuthContext) -> AppResult<()> {
    if !auth.is_admin() {
        return Err(AppError::Forbidden(
            "Chỉ quản trị viên hệ thống mới có quyền truy cập.".to_string(),
        ));
    }
    Ok(())
}

pub(super) fn require_subscription_admin(auth: &AuthContext) -> AppResult<()> {
    if matches!(
        auth.default_role.as_deref(),
        Some("SUPER_ADMIN" | "ADMIN" | "FINANCE_ADMIN")
    ) {
        return Ok(());
    }
    Err(AppError::Forbidden(
        "Bạn không có quyền quản lý thanh toán và gói dịch vụ.".into(),
    ))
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
    pub environment: String,
    pub branch: String,
    pub status: String,
    pub risk_level: String,
    pub ai_summary: Option<String>,
    pub duration: Option<u32>,
    pub started_at: Option<chrono::DateTime<chrono::Utc>>,
    pub finished_at: Option<chrono::DateTime<chrono::Utc>>,
    pub created_at: Option<chrono::DateTime<chrono::Utc>>,
}

/// G1 Decision #4: Read-only deployment history preserving legacy `ai_summary` without exposing internal IDs.
#[utoipa::path(get, path = "/api/v1/admin/deployments", responses((status = 200, body = ApiResponse<Vec<DeploymentHistoryDto>>)))]
pub async fn list_deployments(
    State(state): State<AppState>,
    auth: AuthContext,
) -> AppResult<Json<ApiResponse<Vec<DeploymentHistoryDto>>>> {
    if !matches!(auth.default_role.as_deref(), Some("SUPER_ADMIN" | "ADMIN")) {
        return Err(AppError::Forbidden(
            "Bạn không có quyền xem triển khai hệ thống.".into(),
        ));
    }
    let rows = sqlx::query_as::<_, DeploymentHistoryDto>(
        "SELECT public_id, environment, branch, status, risk_level, ai_summary, duration, started_at, finished_at, created_at
         FROM deployments ORDER BY id DESC LIMIT 50",
    )
    .fetch_all(&state.db)
    .await?;
    Ok(Json(ApiResponse::ok(rows)))
}

/// Approve pending SaaS order, activate teacher subscription, and issue accounting receipt atomically.
pub async fn approve_order(
    State(state): State<AppState>,
    auth: AuthContext,
    Path(public_id): Path<String>,
) -> AppResult<Json<ApiResponse<serde_json::Value>>> {
    require_subscription_admin(&auth)?;
    if !is_valid_public_id(&public_id) {
        return Err(AppError::NotFound("Không tìm thấy đơn hàng.".to_string()));
    }

    let mut tx = state.db.begin().await?;

    #[derive(FromRow)]
    struct OrderRow {
        id: u64,
        order_code: String,
        user_id: u64,
        package_id: u64,
        amount_due: Decimal,
        order_status: String,
        order_type: String,
        payment_method: String,
        payer_name: String,
        payer_email: Option<String>,
        package_name: String,
        duration_days: Option<u32>,
    }

    let payer_id: u64 =
        sqlx::query_scalar("SELECT user_id FROM easyconnect_orders WHERE public_id = ?")
            .bind(&public_id)
            .fetch_optional(&mut *tx)
            .await?
            .ok_or_else(|| AppError::NotFound("Không tìm thấy đơn hàng.".into()))?;
    sqlx::query_scalar::<_, u64>("SELECT id FROM users WHERE id = ? FOR UPDATE")
        .bind(payer_id)
        .fetch_one(&mut *tx)
        .await?;
    let order = sqlx::query_as::<_, OrderRow>(
        "SELECT o.id, o.order_code, o.user_id, o.package_id, o.amount_due, o.order_status, o.type AS order_type, o.payment_method,
                u.name AS payer_name, u.email AS payer_email, p.name AS package_name, p.duration_days
         FROM easyconnect_orders o
         JOIN users u ON u.id = o.user_id
         JOIN easyconnect_packages p ON p.id = o.package_id
         WHERE o.public_id = ? FOR UPDATE OF o",
    )
    .bind(&public_id)
    .fetch_optional(&mut *tx)
    .await?
    .ok_or_else(|| AppError::NotFound("Không tìm thấy đơn hàng.".to_string()))?;

    if !order.order_status.eq_ignore_ascii_case("PENDING")
        && !order.order_status.eq_ignore_ascii_case("pending_approval")
    {
        return Err(AppError::Conflict(
            "Đơn hàng này đã được xử lý trước đó.".to_string(),
        ));
    }

    sqlx::query(
        "UPDATE easyconnect_orders
         SET order_status = 'APPROVED', payment_status = 'PAID', approved_by = ?, approved_at = NOW(), updated_at = NOW()
         WHERE id = ?",
    )
    .bind(auth.user_id)
    .bind(order.id)
    .execute(&mut *tx)
    .await?;

    let days = chrono::Duration::days(i64::from(order.duration_days.unwrap_or(365)));
    let now = chrono::Utc::now();
    let current: Option<(u64, Option<chrono::DateTime<chrono::Utc>>)> = sqlx::query_as(
        "SELECT package_id, expires_at FROM easyconnect_subscriptions
         WHERE user_id = ? AND status = 'ACTIVE' AND (expires_at IS NULL OR expires_at > NOW())
         ORDER BY id DESC LIMIT 1 FOR UPDATE",
    )
    .bind(order.user_id)
    .fetch_optional(&mut *tx)
    .await?;
    if order.order_type == "RENEW"
        && current.is_some_and(|(package_id, _)| package_id != order.package_id)
    {
        return Err(AppError::Conflict(
            "Gói đang dùng đã thay đổi. Cần đối soát đơn gia hạn trước khi duyệt.".into(),
        ));
    }
    if order.order_type == "UPGRADE"
        && current.is_some_and(|(package_id, _)| package_id == order.package_id)
    {
        return Err(AppError::Conflict(
            "Gói nâng cấp đã được kích hoạt. Cần đối soát trước khi duyệt.".into(),
        ));
    }
    let current_expiry = current.and_then(|(_, expiry)| expiry);
    let expiry = match order.order_type.as_str() {
        "UPGRADE" => current_expiry.or_else(|| now.checked_add_signed(days)),
        "RENEW" => current_expiry.unwrap_or(now).checked_add_signed(days),
        _ => now.checked_add_signed(days),
    }
    .ok_or_else(|| AppError::Validation("Thời hạn gói không hợp lệ.".into()))?;

    let previous_status = match order.order_type.as_str() {
        "UPGRADE" => "UPGRADED",
        "RENEW" => "RENEWED",
        _ => "CANCELLED",
    };
    sqlx::query("UPDATE easyconnect_subscriptions SET status = IF(expires_at <= NOW(), 'EXPIRED', ?), updated_at = NOW() WHERE user_id = ? AND status = 'ACTIVE'")
        .bind(previous_status).bind(order.user_id).execute(&mut *tx).await?;
    let subscription_id = sqlx::query(
        "INSERT INTO easyconnect_subscriptions (user_id, package_id, status, starts_at, expires_at, created_at, updated_at)
         VALUES (?, ?, 'ACTIVE', NOW(), ?, NOW(), NOW())",
    )
    .bind(order.user_id)
    .bind(order.package_id)
    .bind(expiry)
    .execute(&mut *tx)
    .await?.last_insert_id();
    sqlx::query(
        "INSERT INTO easyconnect_subscription_transactions
             (user_id, subscription_id, package_id, type, amount, payment_method, payment_status, metadata, created_at, updated_at)
         VALUES (?, ?, ?, ?, ?, ?, 'COMPLETED', ?, NOW(), NOW())",
    )
    .bind(order.user_id).bind(subscription_id).bind(order.package_id).bind(&order.order_type)
    .bind(order.amount_due).bind(&order.payment_method).bind(sqlx::types::Json(json!({"order_code":order.order_code})))
    .execute(&mut *tx).await?;

    let receipt_pub = new_public_id();
    let receipt_number = format!("RC-{}", order.order_code);
    sqlx::query(
        "INSERT INTO easyconnect_receipts (public_id, receipt_number, order_id, user_id, payer_name, payer_email, service_name, amount, payment_method, confirmed_by, confirmed_at, status, created_at, updated_at)
         VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, NOW(), 'ISSUED', NOW(), NOW())",
    )
    .bind(&receipt_pub)
    .bind(&receipt_number)
    .bind(order.id)
    .bind(order.user_id)
    .bind(&order.payer_name)
    .bind(order.payer_email.as_deref())
    .bind(&order.package_name)
    .bind(order.amount_due)
    .bind(&order.payment_method)
    .bind(auth.user_id)
    .execute(&mut *tx)
    .await?;

    tx.commit().await?;

    record_audit(
        &state.db,
        Some(auth.user_id),
        "ADMIN_ORDER_APPROVED_RUST",
        Some("Order"),
        Some(order.id),
        json!({ "order_public_id": public_id, "receipt_number": receipt_number }),
        None,
        None,
    )
    .await;

    Ok(Json(ApiResponse::ok(json!({
        "approved": true,
        "receipt_public_id": receipt_pub,
        "receipt_number": receipt_number
    }))))
}

/// Escape CSV cell against spreadsheet formula injection (`=`, `+`, `-`, `@`, `\t`, `\r`).
pub fn csv_safe_cell(raw: &str) -> String {
    let trimmed = raw.replace('"', "\"\"");
    let first = trimmed.chars().next();
    let neutralized = if matches!(first, Some('=' | '+' | '-' | '@' | '\t' | '\r')) {
        format!("'{trimmed}")
    } else {
        trimmed
    };
    format!("\"{neutralized}\"")
}

pub async fn export_teachers_csv(
    State(state): State<AppState>,
    auth: AuthContext,
) -> AppResult<impl IntoResponse> {
    require_admin(&auth)?;
    let rows = sqlx::query_as::<_, AdminTeacherDto>(
        "SELECT public_id, name, username, email, status, last_login_at
         FROM users WHERE default_role = 'TEACHER' ORDER BY created_at DESC LIMIT 5000",
    )
    .fetch_all(&state.db)
    .await?;

    let mut csv = String::from("public_id,name,username,email,status\n");
    for r in rows {
        csv.push_str(&format!(
            "{},{},{},{},{}\n",
            csv_safe_cell(&r.public_id),
            csv_safe_cell(&r.name),
            csv_safe_cell(r.username.as_deref().unwrap_or("")),
            csv_safe_cell(r.email.as_deref().unwrap_or("")),
            csv_safe_cell(&r.status),
        ));
    }

    Ok((
        StatusCode::OK,
        [
            (
                CONTENT_TYPE,
                HeaderValue::from_static("text/csv; charset=utf-8"),
            ),
            (
                CONTENT_DISPOSITION,
                HeaderValue::from_static("attachment; filename=\"easyconnect-teachers.csv\""),
            ),
        ],
        csv,
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn csv_neutralizes_formula_injection() {
        assert_eq!(csv_safe_cell("=CMD|'/C calc'!A0"), "\"'=CMD|'/C calc'!A0\"");
        assert_eq!(csv_safe_cell("+1+1"), "\"'+1+1\"");
        assert_eq!(csv_safe_cell("Normal Name"), "\"Normal Name\"");
    }
}

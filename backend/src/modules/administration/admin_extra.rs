use crate::app::AppState;
use crate::error::{AppError, AppResult};
use crate::modules::administration::{csv_safe_cell, require_subscription_admin};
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
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sqlx::FromRow;

pub fn extra_router() -> Router<AppState> {
    Router::new()
        .route(
            "/api/v1/admin/plans",
            get(list_admin_plans).post(upsert_admin_plan),
        )
        .route("/api/v1/admin/subscriptions", get(list_admin_subscriptions))
        .route("/api/v1/admin/orders", get(list_admin_orders))
        .route(
            "/api/v1/admin/orders/{public_id}/reject",
            post(reject_admin_order),
        )
        .route("/api/v1/admin/payments", get(list_admin_payments))
        .route("/api/v1/admin/revenue", get(revenue_summary))
        .route("/api/v1/admin/analytics", get(admin_analytics))
        .route(
            "/api/v1/admin/administrators",
            get(list_administrators).post(assign_administrator),
        )
        .route("/api/v1/admin/notifications", post(broadcast_notification))
        .route(
            "/api/v1/admin/export/subscriptions",
            get(export_subscriptions_csv),
        )
        .route("/api/v1/admin/export/payments", get(export_payments_csv))
        .route("/api/v1/admin/export/revenue", get(export_revenue_csv))
}

fn require_admin(auth: &AuthContext) -> AppResult<()> {
    if !auth.is_admin() {
        return Err(AppError::Forbidden(
            "Chỉ quản trị viên hệ thống mới có quyền truy cập.".to_string(),
        ));
    }
    Ok(())
}

#[derive(Debug, Serialize, FromRow)]
pub struct AdminPackageDto {
    pub code: String,
    pub name: String,
    pub description: Option<String>,
    pub price_year: Decimal,
    pub max_active_classes: Option<u32>,
    pub duration_days: Option<u32>,
    pub badge: Option<String>,
    pub is_active: i8,
    pub sort_order: u32,
}

pub async fn list_admin_plans(
    State(state): State<AppState>,
    auth: AuthContext,
) -> AppResult<Json<ApiResponse<Vec<AdminPackageDto>>>> {
    require_admin(&auth)?;
    let rows = sqlx::query_as::<_, AdminPackageDto>(
        "SELECT code, name, description, price_year, max_active_classes, duration_days, badge, is_active, sort_order
         FROM easyconnect_packages ORDER BY sort_order ASC, id ASC",
    )
    .fetch_all(&state.db)
    .await?;
    Ok(Json(ApiResponse::ok(rows)))
}

#[derive(Debug, Deserialize)]
pub struct UpsertPlanRequest {
    pub code: String,
    pub name: String,
    pub description: Option<String>,
    pub price_year: Decimal,
    pub max_active_classes: Option<u32>,
    pub duration_days: Option<u32>,
    pub badge: Option<String>,
    pub is_active: Option<bool>,
}

pub async fn upsert_admin_plan(
    State(state): State<AppState>,
    auth: AuthContext,
    Json(payload): Json<UpsertPlanRequest>,
) -> AppResult<Json<ApiResponse<Value>>> {
    if !matches!(auth.default_role.as_deref(), Some("SUPER_ADMIN" | "ADMIN")) {
        return Err(AppError::Forbidden(
            "Bạn không có quyền sửa gói dịch vụ.".into(),
        ));
    }
    let code = payload.code.trim().to_ascii_lowercase();
    if code.len() < 2 || payload.name.trim().len() < 2 {
        return Err(AppError::Validation(
            "Mã và tên gói cước không hợp lệ.".to_string(),
        ));
    }
    let active = i8::from(payload.is_active.unwrap_or(true));
    sqlx::query(
        "INSERT INTO easyconnect_packages (code, name, description, price_year, max_active_classes, duration_days, badge, is_active, sort_order, created_at, updated_at)
         VALUES (?, ?, ?, ?, ?, ?, ?, ?, 10, NOW(), NOW())
         ON DUPLICATE KEY UPDATE
           name = VALUES(name), description = VALUES(description), price_year = VALUES(price_year),
           max_active_classes = VALUES(max_active_classes), duration_days = VALUES(duration_days),
           badge = VALUES(badge), is_active = VALUES(is_active), updated_at = NOW()",
    )
    .bind(&code)
    .bind(payload.name.trim())
    .bind(payload.description.as_deref())
    .bind(payload.price_year)
    .bind(payload.max_active_classes)
    .bind(payload.duration_days)
    .bind(payload.badge.as_deref())
    .bind(active)
    .execute(&state.db)
    .await?;

    Ok(Json(ApiResponse::ok(
        json!({ "saved": true, "code": code }),
    )))
}

#[derive(Debug, Serialize, FromRow)]
pub struct AdminSubscriptionDto {
    pub user_public_id: String,
    pub user_name: String,
    pub user_email: Option<String>,
    pub package_code: String,
    pub package_name: String,
    pub status: String,
    pub starts_at: Option<chrono::DateTime<chrono::Utc>>,
    pub expires_at: Option<chrono::DateTime<chrono::Utc>>,
}

pub async fn list_admin_subscriptions(
    State(state): State<AppState>,
    auth: AuthContext,
) -> AppResult<Json<ApiResponse<Vec<AdminSubscriptionDto>>>> {
    require_admin(&auth)?;
    let rows = sqlx::query_as::<_, AdminSubscriptionDto>(
        "SELECT u.public_id AS user_public_id, u.name AS user_name, u.email AS user_email,
                p.code AS package_code, p.name AS package_name, s.status, s.starts_at, s.expires_at
         FROM easyconnect_subscriptions s
         JOIN users u ON u.id = s.user_id
         JOIN easyconnect_packages p ON p.id = s.package_id
         ORDER BY s.updated_at DESC, s.id DESC LIMIT 200",
    )
    .fetch_all(&state.db)
    .await?;
    Ok(Json(ApiResponse::ok(rows)))
}

#[derive(Debug, Serialize, FromRow)]
pub struct AdminOrderDto {
    pub public_id: String,
    pub order_code: String,
    pub user_public_id: String,
    pub user_name: String,
    pub package_name: String,
    pub amount_due: Decimal,
    pub order_status: String,
    pub payment_status: String,
    pub payment_method: String,
    pub created_at: Option<chrono::DateTime<chrono::Utc>>,
}

pub async fn list_admin_orders(
    State(state): State<AppState>,
    auth: AuthContext,
) -> AppResult<Json<ApiResponse<Vec<AdminOrderDto>>>> {
    require_admin(&auth)?;
    let rows = sqlx::query_as::<_, AdminOrderDto>(
        "SELECT o.public_id, o.order_code, u.public_id AS user_public_id, u.name AS user_name,
                p.name AS package_name, o.amount_due, o.order_status, o.payment_status, o.payment_method, o.created_at
         FROM easyconnect_orders o
         JOIN users u ON u.id = o.user_id
         JOIN easyconnect_packages p ON p.id = o.package_id
         ORDER BY o.created_at DESC LIMIT 200",
    )
    .fetch_all(&state.db)
    .await?;
    Ok(Json(ApiResponse::ok(rows)))
}

#[derive(Debug, Deserialize)]
pub struct RejectOrderRequest {
    pub reason: Option<String>,
}

pub async fn reject_admin_order(
    State(state): State<AppState>,
    auth: AuthContext,
    Path(public_id): Path<String>,
    Json(payload): Json<RejectOrderRequest>,
) -> AppResult<Json<ApiResponse<Value>>> {
    require_subscription_admin(&auth)?;
    if !is_valid_public_id(&public_id) {
        return Err(AppError::NotFound("Không tìm thấy đơn hàng.".to_string()));
    }
    let reason = payload
        .reason
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or("Không đủ điều kiện xác nhận thanh toán");

    let affected = sqlx::query(
        "UPDATE easyconnect_orders
         SET order_status = 'REJECTED', payment_status = 'FAILED', rejected_by = ?, rejected_at = NOW(), rejection_reason = ?, updated_at = NOW()
         WHERE public_id = ? AND LOWER(order_status) IN ('pending', 'pending_approval')",
    )
    .bind(auth.user_id)
    .bind(reason)
    .bind(&public_id)
    .execute(&state.db)
    .await?
    .rows_affected();

    if affected == 0 {
        return Err(AppError::Conflict(
            "Đơn hàng không tồn tại hoặc không ở trạng thái chờ duyệt.".to_string(),
        ));
    }
    Ok(Json(ApiResponse::ok(
        json!({ "rejected": true, "order_public_id": public_id }),
    )))
}

#[derive(Debug, Serialize, FromRow)]
pub struct AdminPaymentReceiptDto {
    pub public_id: String,
    pub receipt_number: String,
    pub payer_name: String,
    pub payer_email: Option<String>,
    pub service_name: String,
    pub amount: Decimal,
    pub payment_method: String,
    pub status: String,
    pub confirmed_at: chrono::DateTime<chrono::Utc>,
}

pub async fn list_admin_payments(
    State(state): State<AppState>,
    auth: AuthContext,
) -> AppResult<Json<ApiResponse<Vec<AdminPaymentReceiptDto>>>> {
    require_admin(&auth)?;
    let rows = sqlx::query_as::<_, AdminPaymentReceiptDto>(
        "SELECT public_id, receipt_number, payer_name, payer_email, service_name, amount, payment_method, status, confirmed_at
         FROM easyconnect_receipts
         ORDER BY confirmed_at DESC LIMIT 200",
    )
    .fetch_all(&state.db)
    .await?;
    Ok(Json(ApiResponse::ok(rows)))
}

#[derive(Debug, Serialize, FromRow)]
pub struct GrowthMetricDto {
    pub metric_date: chrono::NaiveDate,
    pub new_teachers: u32,
    pub active_teachers: u32,
    pub paid_teachers: u32,
    pub new_subscriptions: u32,
    pub renewals: u32,
    pub gross_revenue: Decimal,
    pub refund_amount: Decimal,
    pub net_revenue: Decimal,
}

pub async fn revenue_summary(
    State(state): State<AppState>,
    auth: AuthContext,
) -> AppResult<Json<ApiResponse<Value>>> {
    require_admin(&auth)?;
    let total_receipts_revenue: Decimal = sqlx::query_scalar(
        "SELECT COALESCE(SUM(amount), 0) FROM easyconnect_receipts WHERE status = 'ISSUED'",
    )
    .fetch_one(&state.db)
    .await?;
    let total_issued_count: i64 =
        sqlx::query_scalar("SELECT COUNT(*) FROM easyconnect_receipts WHERE status = 'ISSUED'")
            .fetch_one(&state.db)
            .await?;
    let daily = sqlx::query_as::<_, GrowthMetricDto>(
        "SELECT metric_date, new_teachers, active_teachers, paid_teachers, new_subscriptions, renewals, gross_revenue, refund_amount, net_revenue
         FROM growth_metrics_daily ORDER BY metric_date DESC LIMIT 60",
    )
    .fetch_all(&state.db)
    .await?;

    Ok(Json(ApiResponse::ok(json!({
        "total_receipts_revenue": total_receipts_revenue,
        "total_issued_count": total_issued_count,
        "daily_metrics": daily
    }))))
}

pub async fn admin_analytics(
    State(state): State<AppState>,
    auth: AuthContext,
) -> AppResult<Json<ApiResponse<Value>>> {
    require_admin(&auth)?;
    let attempts_total: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM quiz_attempts")
        .fetch_one(&state.db)
        .await?;
    let submissions_total: i64 =
        sqlx::query_scalar("SELECT COUNT(*) FROM submissions WHERE deleted_at IS NULL")
            .fetch_one(&state.db)
            .await?;
    let questions_total: i64 =
        sqlx::query_scalar("SELECT COUNT(*) FROM questions WHERE deleted_at IS NULL")
            .fetch_one(&state.db)
            .await?;
    let active_subs: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM easyconnect_subscriptions WHERE status = 'ACTIVE'",
    )
    .fetch_one(&state.db)
    .await?;

    Ok(Json(ApiResponse::ok(json!({
        "attempts_total": attempts_total,
        "submissions_total": submissions_total,
        "questions_total": questions_total,
        "active_subscriptions": active_subs
    }))))
}

#[derive(Debug, Serialize, FromRow)]
pub struct AdministratorDto {
    pub public_id: String,
    pub name: String,
    pub username: Option<String>,
    pub email: Option<String>,
    pub default_role: Option<String>,
    pub status: String,
}

pub async fn list_administrators(
    State(state): State<AppState>,
    auth: AuthContext,
) -> AppResult<Json<ApiResponse<Vec<AdministratorDto>>>> {
    require_admin(&auth)?;
    let rows = sqlx::query_as::<_, AdministratorDto>(
        "SELECT public_id, name, username, email, default_role, status
         FROM users
         WHERE default_role IN ('SUPER_ADMIN', 'ADMIN', 'FINANCE_ADMIN', 'SUPPORT_ADMIN', 'VIEWER')
         ORDER BY created_at DESC",
    )
    .fetch_all(&state.db)
    .await?;
    Ok(Json(ApiResponse::ok(rows)))
}

#[derive(Debug, Deserialize)]
pub struct AssignAdminRequest {
    pub user_public_id: String,
    pub role: String,
}

pub async fn assign_administrator(
    State(state): State<AppState>,
    auth: AuthContext,
    Json(payload): Json<AssignAdminRequest>,
) -> AppResult<Json<ApiResponse<Value>>> {
    if auth.default_role.as_deref() != Some("SUPER_ADMIN") {
        return Err(AppError::Forbidden(
            "Chỉ SUPER_ADMIN mới được phân quyền quản trị.".to_string(),
        ));
    }
    if !is_valid_public_id(&payload.user_public_id) {
        return Err(AppError::Validation(
            "user_public_id không hợp lệ.".to_string(),
        ));
    }
    let role = payload.role.trim().to_ascii_uppercase();
    if !matches!(
        role.as_str(),
        "SUPER_ADMIN" | "ADMIN" | "FINANCE_ADMIN" | "SUPPORT_ADMIN" | "VIEWER" | "TEACHER"
    ) {
        return Err(AppError::Validation("Vai trò không hợp lệ.".to_string()));
    }

    let mut tx = state.db.begin().await?;
    let active_super_admins: Vec<u64> = sqlx::query_scalar(
        "SELECT id FROM users WHERE default_role = 'SUPER_ADMIN' AND status = 'ACTIVE' ORDER BY id FOR UPDATE",
    ).fetch_all(&mut *tx).await?;
    if !active_super_admins.contains(&auth.user_id) {
        return Err(AppError::Forbidden(
            "Quyền SUPER_ADMIN của bạn đã thay đổi.".into(),
        ));
    }
    let (target_id, old_role): (u64, Option<String>) =
        sqlx::query_as("SELECT id, default_role FROM users WHERE public_id = ? FOR UPDATE")
            .bind(&payload.user_public_id)
            .fetch_optional(&mut *tx)
            .await?
            .ok_or_else(|| AppError::NotFound("Không tìm thấy người dùng.".into()))?;
    if role != "SUPER_ADMIN" && active_super_admins.as_slice() == [target_id] {
        return Err(AppError::Conflict(
            "Không thể hạ quyền Super Admin đang hoạt động cuối cùng.".into(),
        ));
    }
    if old_role.as_deref() == Some(role.as_str()) {
        return Ok(Json(ApiResponse::ok(
            json!({ "updated": false, "role": role }),
        )));
    }
    sqlx::query("UPDATE users SET default_role = ?, updated_at = NOW() WHERE id = ?")
        .bind(&role)
        .bind(target_id)
        .execute(&mut *tx)
        .await?;
    tx.commit().await?;

    record_audit(
        &state.db,
        Some(auth.user_id),
        "ADMIN_ROLE_UPDATED",
        Some("User"),
        None,
        json!({ "target_public_id": payload.user_public_id, "old_role": old_role, "new_role": role }),
        None,
        None,
    )
    .await;

    Ok(Json(ApiResponse::ok(
        json!({ "updated": true, "role": role }),
    )))
}

#[derive(Debug, Deserialize)]
pub struct BroadcastNotificationRequest {
    pub title: String,
    pub body: String,
    pub target_role: Option<String>,
    pub priority: Option<String>,
    pub action_url: Option<String>,
}

pub async fn broadcast_notification(
    State(state): State<AppState>,
    auth: AuthContext,
    Json(payload): Json<BroadcastNotificationRequest>,
) -> AppResult<Json<ApiResponse<Value>>> {
    if !matches!(
        auth.default_role.as_deref(),
        Some("SUPER_ADMIN" | "ADMIN" | "SUPPORT_ADMIN")
    ) {
        return Err(AppError::Forbidden(
            "Vai trò hiện tại không được gửi thông báo.".into(),
        ));
    }
    let title = payload.title.trim();
    let body = payload.body.trim();
    if !(1..=200).contains(&title.chars().count()) || !(1..=20_000).contains(&body.chars().count())
    {
        return Err(AppError::Validation(
            "Tiêu đề tối đa 200 ký tự và nội dung tối đa 20.000 ký tự.".to_string(),
        ));
    }

    let target = payload
        .target_role
        .as_deref()
        .unwrap_or("ALL")
        .to_ascii_uppercase();
    let priority = payload
        .priority
        .as_deref()
        .unwrap_or("NORMAL")
        .to_ascii_uppercase();
    if !matches!(target.as_str(), "ALL" | "TEACHER" | "STUDENT")
        || !matches!(priority.as_str(), "LOW" | "NORMAL" | "HIGH" | "URGENT")
    {
        return Err(AppError::Validation(
            "Nhóm người nhận hoặc độ ưu tiên không hợp lệ.".into(),
        ));
    }

    let recipient_ids: Vec<u64> = match target.as_str() {
        "TEACHER" | "STUDENT" => {
            sqlx::query_scalar(
                "SELECT id FROM users WHERE status = 'ACTIVE' AND default_role = ? LIMIT 5000",
            )
            .bind(&target)
            .fetch_all(&state.db)
            .await?
        }
        _ => {
            sqlx::query_scalar("SELECT id FROM users WHERE status = 'ACTIVE' LIMIT 5000")
                .fetch_all(&state.db)
                .await?
        }
    };

    let mut tx = state.db.begin().await?;
    let notif_pub = new_public_id();
    let notif_id = sqlx::query(
        "INSERT INTO notifications (public_id, created_by, type, priority, title, body, action_url, target_type, target_id, status, sent_at, total_recipients, read_count, created_at, updated_at)
         VALUES (?, ?, 'SYSTEM_ANNOUNCEMENT', ?, ?, ?, ?, ?, NULL, 'SENT', NOW(), ?, 0, NOW(), NOW())",
    )
    .bind(&notif_pub)
    .bind(auth.user_id)
    .bind(&priority)
    .bind(title)
    .bind(body)
    .bind(payload.action_url.as_deref())
    .bind(&target)
    .bind(recipient_ids.len() as u32)
    .execute(&mut *tx)
    .await?
    .last_insert_id();

    for uid in &recipient_ids {
        let nr_pub = new_public_id();
        sqlx::query(
            "INSERT INTO notification_recipients (public_id, notification_id, user_id, delivered_at, created_at, updated_at)
             VALUES (?, ?, ?, NOW(), NOW(), NOW())",
        )
        .bind(&nr_pub)
        .bind(notif_id)
        .bind(uid)
        .execute(&mut *tx)
        .await?;
    }
    if crate::modules::notifications::web_push::configuration(&state.config).is_some() {
        crate::modules::notifications::web_push::enqueue(&mut tx, notif_id).await?;
    }
    tx.commit().await?;

    Ok(Json(ApiResponse::ok(json!({
        "notification_public_id": notif_pub,
        "recipients": recipient_ids.len()
    }))))
}

pub async fn export_subscriptions_csv(
    State(state): State<AppState>,
    auth: AuthContext,
) -> AppResult<impl IntoResponse> {
    require_admin(&auth)?;
    let rows = sqlx::query_as::<_, AdminSubscriptionDto>(
        "SELECT u.public_id AS user_public_id, u.name AS user_name, u.email AS user_email,
                p.code AS package_code, p.name AS package_name, s.status, s.starts_at, s.expires_at
         FROM easyconnect_subscriptions s
         JOIN users u ON u.id = s.user_id
         JOIN easyconnect_packages p ON p.id = s.package_id
         ORDER BY s.id DESC LIMIT 5000",
    )
    .fetch_all(&state.db)
    .await?;

    let mut csv =
        String::from("user_public_id,user_name,user_email,package_code,package_name,status\n");
    for r in rows {
        csv.push_str(&format!(
            "{},{},{},{},{},{}\n",
            csv_safe_cell(&r.user_public_id),
            csv_safe_cell(&r.user_name),
            csv_safe_cell(r.user_email.as_deref().unwrap_or("")),
            csv_safe_cell(&r.package_code),
            csv_safe_cell(&r.package_name),
            csv_safe_cell(&r.status),
        ));
    }
    Ok(csv_response("easyconnect-subscriptions.csv", csv))
}

pub async fn export_payments_csv(
    State(state): State<AppState>,
    auth: AuthContext,
) -> AppResult<impl IntoResponse> {
    require_admin(&auth)?;
    let rows = sqlx::query_as::<_, AdminPaymentReceiptDto>(
        "SELECT public_id, receipt_number, payer_name, payer_email, service_name, amount, payment_method, status, confirmed_at
         FROM easyconnect_receipts ORDER BY confirmed_at DESC LIMIT 5000",
    )
    .fetch_all(&state.db)
    .await?;

    let mut csv = String::from(
        "public_id,receipt_number,payer_name,payer_email,service_name,amount,payment_method,status\n",
    );
    for r in rows {
        csv.push_str(&format!(
            "{},{},{},{},{},{},{},{}\n",
            csv_safe_cell(&r.public_id),
            csv_safe_cell(&r.receipt_number),
            csv_safe_cell(&r.payer_name),
            csv_safe_cell(r.payer_email.as_deref().unwrap_or("")),
            csv_safe_cell(&r.service_name),
            csv_safe_cell(&r.amount.to_string()),
            csv_safe_cell(&r.payment_method),
            csv_safe_cell(&r.status),
        ));
    }
    Ok(csv_response("easyconnect-payments.csv", csv))
}

pub async fn export_revenue_csv(
    State(state): State<AppState>,
    auth: AuthContext,
) -> AppResult<impl IntoResponse> {
    require_admin(&auth)?;
    let rows = sqlx::query_as::<_, GrowthMetricDto>(
        "SELECT metric_date, new_teachers, active_teachers, paid_teachers, new_subscriptions, renewals, gross_revenue, refund_amount, net_revenue
         FROM growth_metrics_daily ORDER BY metric_date DESC LIMIT 365",
    )
    .fetch_all(&state.db)
    .await?;

    let mut csv = String::from(
        "metric_date,new_teachers,active_teachers,paid_teachers,new_subscriptions,renewals,gross_revenue,refund_amount,net_revenue\n",
    );
    for r in rows {
        csv.push_str(&format!(
            "{},{},{},{},{},{},{},{},{}\n",
            csv_safe_cell(&r.metric_date.to_string()),
            r.new_teachers,
            r.active_teachers,
            r.paid_teachers,
            r.new_subscriptions,
            r.renewals,
            csv_safe_cell(&r.gross_revenue.to_string()),
            csv_safe_cell(&r.refund_amount.to_string()),
            csv_safe_cell(&r.net_revenue.to_string()),
        ));
    }
    Ok(csv_response("easyconnect-revenue.csv", csv))
}

fn csv_response(filename: &str, csv: String) -> impl IntoResponse {
    let disp = HeaderValue::from_str(&format!("attachment; filename=\"{filename}\""))
        .unwrap_or_else(|_| HeaderValue::from_static("attachment; filename=\"export.csv\""));
    (
        StatusCode::OK,
        [
            (
                CONTENT_TYPE,
                HeaderValue::from_static("text/csv; charset=utf-8"),
            ),
            (CONTENT_DISPOSITION, disp),
        ],
        csv,
    )
}

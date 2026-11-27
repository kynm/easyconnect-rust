use crate::app::AppState;
use crate::error::{AppError, AppResult};
use crate::modules::auth::AuthContext;
use crate::shared::{ApiResponse, new_public_id};
use axum::extract::State;
use axum::routing::get;
use axum::{Json, Router};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use utoipa::ToSchema;

mod orders;
pub mod vietqr;

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/api/v1/packages", get(list_packages))
        .route("/api/v1/subscription", get(current_subscription))
        .route("/api/v1/orders", get(orders::list).post(create_order))
        .merge(orders::router())
}

#[derive(Debug, Serialize, FromRow, ToSchema)]
pub struct PackageDto {
    pub code: String,
    pub name: String,
    pub description: Option<String>,
    pub price_year: Decimal,
    pub max_active_classes: Option<u32>,
    pub duration_days: Option<u32>,
    pub badge: Option<String>,
}

#[utoipa::path(get, path = "/api/v1/packages", responses((status = 200, body = ApiResponse<Vec<PackageDto>>)))]
pub async fn list_packages(
    State(state): State<AppState>,
) -> AppResult<Json<ApiResponse<Vec<PackageDto>>>> {
    let rows = sqlx::query_as::<_, PackageDto>(
        "SELECT code, name, description, price_year, max_active_classes, duration_days, badge
         FROM easyconnect_packages WHERE is_active = 1 ORDER BY sort_order ASC, id ASC",
    )
    .fetch_all(&state.db)
    .await?;
    Ok(Json(ApiResponse::ok(rows)))
}

#[derive(Debug, Serialize, ToSchema)]
pub struct SubscriptionSummaryDto {
    pub package_code: String,
    pub package_name: String,
    pub status: String,
    pub max_active_classes: Option<u32>,
    pub active_classes_count: u32,
    pub storage_used_bytes: u64,
    pub expires_at: Option<chrono::DateTime<chrono::Utc>>,
}

#[utoipa::path(get, path = "/api/v1/subscription", responses((status = 200, body = ApiResponse<SubscriptionSummaryDto>)))]
pub async fn current_subscription(
    State(state): State<AppState>,
    auth: AuthContext,
) -> AppResult<Json<ApiResponse<SubscriptionSummaryDto>>> {
    auth.require_role("teacher")?;

    #[derive(FromRow)]
    struct SubRow {
        code: String,
        name: String,
        status: String,
        max_active_classes: Option<u32>,
        expires_at: Option<chrono::DateTime<chrono::Utc>>,
    }

    let sub = sqlx::query_as::<_, SubRow>(
        "SELECT p.code, p.name, s.status, p.max_active_classes, s.expires_at
         FROM easyconnect_subscriptions s
         JOIN easyconnect_packages p ON p.id = s.package_id
         WHERE s.user_id = ?
         ORDER BY s.id DESC LIMIT 1",
    )
    .bind(auth.user_id)
    .fetch_optional(&state.db)
    .await?;

    #[derive(FromRow)]
    struct UsageRow {
        active_classes_count: u32,
        storage_used_bytes: u64,
    }
    let usage = sqlx::query_as::<_, UsageRow>(
        "SELECT active_classes_count, storage_used_bytes FROM teacher_usages WHERE user_id = ? LIMIT 1",
    )
    .bind(auth.user_id)
    .fetch_optional(&state.db)
    .await?;

    let (active_classes_count, storage_used_bytes) = usage
        .map(|u| (u.active_classes_count, u.storage_used_bytes))
        .unwrap_or((0, 0));

    let dto = match sub {
        Some(s) => SubscriptionSummaryDto {
            package_code: s.code,
            package_name: s.name,
            status: s.status,
            max_active_classes: s.max_active_classes,
            active_classes_count,
            storage_used_bytes,
            expires_at: s.expires_at,
        },
        None => SubscriptionSummaryDto {
            package_code: "FREE".to_string(),
            package_name: "Miễn phí".to_string(),
            status: "ACTIVE".to_string(),
            max_active_classes: Some(2),
            active_classes_count,
            storage_used_bytes,
            expires_at: None,
        },
    };

    Ok(Json(ApiResponse::ok(dto)))
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct CreateOrderRequest {
    pub package_code: String,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct OrderDto {
    pub public_id: String,
    pub order_code: String,
    pub amount_due: Decimal,
    pub order_status: String,
    pub payment_status: String,
}

#[utoipa::path(post, path = "/api/v1/orders", request_body = CreateOrderRequest, responses((status = 200, body = ApiResponse<OrderDto>)))]
pub async fn create_order(
    State(state): State<AppState>,
    auth: AuthContext,
    Json(payload): Json<CreateOrderRequest>,
) -> AppResult<Json<ApiResponse<OrderDto>>> {
    auth.require_role("teacher")?;

    #[derive(FromRow)]
    struct PkgRow {
        id: u64,
        price_year: Decimal,
    }

    let mut tx = state.db.begin().await?;
    sqlx::query_scalar::<_, u64>("SELECT id FROM users WHERE id = ? FOR UPDATE")
        .bind(auth.user_id)
        .fetch_one(&mut *tx)
        .await?;
    let pkg = sqlx::query_as::<_, PkgRow>(
        "SELECT id, price_year FROM easyconnect_packages WHERE UPPER(code) = UPPER(?) AND is_active = 1 LIMIT 1",
    )
    .bind(payload.package_code.trim())
    .fetch_optional(&mut *tx)
    .await?
    .ok_or_else(|| AppError::NotFound("Gói dịch vụ không tồn tại.".to_string()))?;

    if pkg.price_year <= Decimal::ZERO {
        return Err(AppError::Validation(
            "Gói miễn phí không cần tạo đơn thanh toán.".into(),
        ));
    }
    let current: Option<(u64, Decimal)> = sqlx::query_as(
        "SELECT p.id, p.price_year FROM easyconnect_subscriptions s JOIN easyconnect_packages p ON p.id = s.package_id
         WHERE s.user_id = ? AND s.status = 'ACTIVE' AND (s.expires_at IS NULL OR s.expires_at > NOW())
         ORDER BY s.id DESC LIMIT 1",
    )
    .bind(auth.user_id).fetch_optional(&mut *tx).await?;
    let (order_type, discount) = match current {
        Some((id, _)) if id == pkg.id => ("RENEW", Decimal::ZERO),
        Some((_, price)) if price > Decimal::ZERO && pkg.price_year <= price => {
            return Err(AppError::Validation(
                "Chỉ có thể nâng cấp lên gói cao hơn.".into(),
            ));
        }
        Some((_, price)) if price > Decimal::ZERO => ("UPGRADE", price),
        _ => ("NEW", Decimal::ZERO),
    };
    let amount_due = pkg.price_year - discount;
    let pending: Option<(String, String, String, String)> = sqlx::query_as(
        "SELECT public_id, order_code, order_status, payment_status FROM easyconnect_orders
         WHERE user_id = ? AND package_id = ? AND type = ? AND amount_due = ?
           AND LOWER(order_status) IN ('pending', 'pending_approval') AND LOWER(payment_status) = 'unpaid'
         ORDER BY id DESC LIMIT 1",
    )
    .bind(auth.user_id).bind(pkg.id).bind(order_type).bind(amount_due)
    .fetch_optional(&mut *tx).await?;
    if let Some((public_id, order_code, order_status, payment_status)) = pending {
        return Ok(Json(ApiResponse::ok(OrderDto {
            public_id,
            order_code,
            amount_due,
            order_status,
            payment_status,
        })));
    }

    let public_id = new_public_id();
    let order_code = format!("EC{}", &public_id[16..]);

    sqlx::query(
        "INSERT INTO easyconnect_orders (public_id, order_code, user_id, package_id, type, original_amount, discount_amount, amount_due, order_status, payment_status, payment_method, created_at, updated_at)
         VALUES (?, ?, ?, ?, ?, ?, ?, ?, 'pending_approval', 'unpaid', 'BANK_TRANSFER', NOW(), NOW())",
    )
    .bind(&public_id)
    .bind(&order_code)
    .bind(auth.user_id)
    .bind(pkg.id)
    .bind(order_type)
    .bind(pkg.price_year)
    .bind(discount)
    .bind(amount_due)
    .execute(&mut *tx)
    .await?;
    tx.commit().await?;

    Ok(Json(ApiResponse::ok(OrderDto {
        public_id,
        order_code,
        amount_due,
        order_status: "pending_approval".to_string(),
        payment_status: "unpaid".to_string(),
    })))
}

use super::vietqr::PaymentDetails;
use crate::app::AppState;
use crate::error::{AppError, AppResult};
use crate::modules::auth::AuthContext;
use crate::security::audit::record_audit;
use crate::shared::{ApiResponse, is_valid_public_id};
use axum::extract::{Path, State};
use axum::http::header::CACHE_CONTROL;
use axum::response::IntoResponse;
use axum::routing::{get, post};
use axum::{Json, Router};
use chrono::{DateTime, Utc};
use rust_decimal::Decimal;
use serde::Serialize;
use serde_json::{Value, json};
use sqlx::FromRow;

pub(super) fn router() -> Router<AppState> {
    Router::new()
        .route("/api/v1/orders/{public_id}", get(show))
        .route("/api/v1/orders/{public_id}/cancel", post(cancel))
}

#[derive(FromRow, Serialize)]
struct OrderRow {
    #[serde(skip)]
    id: u64,
    public_id: String,
    order_code: String,
    package_name: String,
    order_type: String,
    original_amount: Decimal,
    discount_amount: Decimal,
    amount_due: Decimal,
    order_status: String,
    payment_status: String,
    created_at: Option<DateTime<Utc>>,
}

impl OrderRow {
    fn can_pay(&self) -> bool {
        (self.order_status.eq_ignore_ascii_case("PENDING")
            || self.order_status.eq_ignore_ascii_case("pending_approval"))
            && self.payment_status.eq_ignore_ascii_case("unpaid")
    }
}

#[derive(FromRow, Serialize)]
struct Receipt {
    public_id: String,
    receipt_number: String,
    service_name: String,
    amount: Decimal,
    confirmed_at: DateTime<Utc>,
    status: String,
}

pub(super) async fn list(
    State(state): State<AppState>,
    auth: AuthContext,
) -> AppResult<impl IntoResponse> {
    auth.require_role("teacher")?;
    let rows = sqlx::query_as::<_, OrderRow>(
        "SELECT o.id, o.public_id, o.order_code, p.name AS package_name, o.type AS order_type, o.original_amount,
                o.discount_amount, o.amount_due, o.order_status, o.payment_status, o.created_at
         FROM easyconnect_orders o JOIN easyconnect_packages p ON p.id = o.package_id
         WHERE o.user_id = ? ORDER BY o.created_at DESC, o.id DESC LIMIT 100",
    )
    .bind(auth.user_id).fetch_all(&state.db).await?;
    Ok((
        [(CACHE_CONTROL, "private, no-store")],
        Json(ApiResponse::ok(rows)),
    ))
}

async fn show(
    State(state): State<AppState>,
    auth: AuthContext,
    Path(public_id): Path<String>,
) -> AppResult<impl IntoResponse> {
    auth.require_role("teacher")?;
    if !is_valid_public_id(&public_id) {
        return Err(missing());
    }
    let order = sqlx::query_as::<_, OrderRow>(
        "SELECT o.id, o.public_id, o.order_code, p.name AS package_name, o.type AS order_type, o.original_amount,
                o.discount_amount, o.amount_due, o.order_status, o.payment_status, o.created_at
         FROM easyconnect_orders o JOIN easyconnect_packages p ON p.id = o.package_id
         WHERE o.user_id = ? AND o.public_id = ?",
    )
    .bind(auth.user_id).bind(public_id).fetch_optional(&state.db).await?.ok_or_else(missing)?;
    let receipt = sqlx::query_as::<_, Receipt>(
        "SELECT public_id, receipt_number, service_name, amount, confirmed_at, status
         FROM easyconnect_receipts WHERE order_id = ? AND user_id = ?",
    )
    .bind(order.id)
    .bind(auth.user_id)
    .fetch_optional(&state.db)
    .await?;
    let can_pay = order.can_pay();
    let payment: Option<PaymentDetails> = state
        .config
        .vietqr
        .as_ref()
        .filter(|_| can_pay)
        .and_then(|bank| bank.details(&order.order_code, order.amount_due));
    Ok((
        [(CACHE_CONTROL, "private, no-store")],
        Json(ApiResponse::ok(json!({
            "order": order, "payment": payment, "can_cancel": can_pay, "receipt": receipt
        }))),
    ))
}

async fn cancel(
    State(state): State<AppState>,
    auth: AuthContext,
    Path(public_id): Path<String>,
) -> AppResult<Json<ApiResponse<Value>>> {
    auth.require_role("teacher")?;
    if !is_valid_public_id(&public_id) {
        return Err(missing());
    }
    let mut tx = state.db.begin().await?;
    let (id, order_status, payment_status): (u64, String, String) = sqlx::query_as(
        "SELECT id, order_status, payment_status FROM easyconnect_orders WHERE public_id = ? AND user_id = ? FOR UPDATE",
    )
    .bind(&public_id).bind(auth.user_id).fetch_optional(&mut *tx).await?.ok_or_else(missing)?;
    if order_status.eq_ignore_ascii_case("cancelled") {
        return Ok(Json(ApiResponse::ok(
            json!({"public_id":public_id,"order_status":"cancelled"}),
        )));
    }
    if !(order_status.eq_ignore_ascii_case("PENDING")
        || order_status.eq_ignore_ascii_case("pending_approval"))
        || !payment_status.eq_ignore_ascii_case("unpaid")
    {
        return Err(AppError::Conflict(
            "Chỉ có thể hủy đơn chưa thanh toán và đang chờ duyệt.".into(),
        ));
    }
    sqlx::query(
        "UPDATE easyconnect_orders SET order_status = 'cancelled', updated_at = NOW() WHERE id = ?",
    )
    .bind(id)
    .execute(&mut *tx)
    .await?;
    tx.commit().await?;
    record_audit(
        &state.db,
        Some(auth.user_id),
        "ORDER_CANCEL",
        Some("Order"),
        Some(id),
        json!({"public_id":public_id}),
        None,
        None,
    )
    .await;
    Ok(Json(ApiResponse::ok(
        json!({"public_id":public_id,"order_status":"cancelled"}),
    )))
}

fn missing() -> AppError {
    AppError::NotFound("Không tìm thấy đơn hàng.".into())
}

use crate::config::AppConfig;
use crate::database;
use crate::integrations::{google_auth, google_drive};
use crate::middleware::{metrics_middleware, security_headers};
use crate::modules::{
    administration, assignments, auth, billing, classrooms, examinations, notifications,
    question_bank, resources, tenants,
};
use crate::shared::AppMetrics;
use axum::extract::State;
use axum::http::StatusCode;
use axum::response::IntoResponse;
use axum::routing::get;
use axum::{Json, Router, middleware};
use serde_json::json;
use sqlx::MySqlPool;
use std::sync::Arc;
use std::time::Duration;
use tower_http::compression::CompressionLayer;
use tower_http::limit::RequestBodyLimitLayer;
use tower_http::timeout::TimeoutLayer;
use tower_http::trace::TraceLayer;
use utoipa::OpenApi;
use utoipa_swagger_ui::SwaggerUi;

#[derive(Clone)]
pub struct AppState {
    pub config: Arc<AppConfig>,
    pub db: MySqlPool,
    pub metrics: Arc<AppMetrics>,
}

#[derive(OpenApi)]
#[openapi(
    paths(
        auth::login,
        auth::register,
        auth::logout,
        auth::session_info,
        auth::me,
        auth::list_workspaces,
        classrooms::list_classes,
        classrooms::create_class,
        classrooms::show_class,
        classrooms::join_class,
        classrooms::list_members,
        examinations::list_quizzes,
        examinations::start_attempt,
        examinations::save_answer,
        examinations::submit_attempt,
    ),
    info(
        title = "EasyConnect Rust API",
        version = "1.0.0",
        description = "Independent EasyConnect Modular Monolith API (Zero EasyCheck Integration)"
    )
)]
pub struct ApiDoc;

pub fn build_router(state: AppState) -> Router {
    let mut router = Router::new()
        .route("/health/live", get(health_live))
        .route("/up", get(health_live))
        .route("/health/ready", get(health_ready))
        .route("/metrics", get(metrics_handler))
        .merge(tenants::router())
        .merge(auth::router())
        .merge(google_auth::router())
        .merge(google_drive::router())
        .merge(classrooms::router())
        .merge(question_bank::router())
        .merge(examinations::router())
        .merge(assignments::router())
        .merge(resources::router())
        .merge(billing::router())
        .merge(notifications::router())
        .merge(administration::router());

    // Expose OpenAPI Swagger UI in non-production environments
    if !state.config.is_production() {
        router =
            router.merge(SwaggerUi::new("/api/docs").url("/api/openapi.json", ApiDoc::openapi()));
    }

    router
        .layer(middleware::from_fn_with_state(
            state.clone(),
            metrics_middleware,
        ))
        .layer(middleware::from_fn(security_headers))
        .layer(CompressionLayer::new())
        .layer(RequestBodyLimitLayer::new(52 * 1024 * 1024)) // 52 MiB ceiling
        .layer(TimeoutLayer::with_status_code(
            StatusCode::REQUEST_TIMEOUT,
            Duration::from_secs(30),
        ))
        .layer(TraceLayer::new_for_http())
        .with_state(state)
}

async fn health_live() -> impl IntoResponse {
    (StatusCode::OK, Json(json!({ "status": "ok" })))
}

async fn health_ready(State(state): State<AppState>) -> impl IntoResponse {
    match database::ping(&state.db).await {
        Ok(()) => (StatusCode::OK, Json(json!({ "status": "ready" }))),
        Err(_) => (
            StatusCode::SERVICE_UNAVAILABLE,
            Json(json!({ "status": "unavailable" })),
        ),
    }
}

async fn metrics_handler(State(state): State<AppState>) -> impl IntoResponse {
    let body = state
        .metrics
        .render_prometheus(state.db.size(), state.db.num_idle());
    (
        StatusCode::OK,
        [("content-type", "text/plain; version=0.0.4; charset=utf-8")],
        body,
    )
}

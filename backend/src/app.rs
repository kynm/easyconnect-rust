use crate::config::AppConfig;
use crate::database;
use crate::integrations::{google_auth, google_drive};
use crate::middleware::{auth_rate_limit, gateway_auth, metrics_middleware, security_headers};
use crate::modules::{
    administration, assignments, auth, billing, classrooms, examinations, notifications,
    public_pages, question_bank, resources, roadmaps, tenants,
};
use crate::shared::AppMetrics;
use axum::extract::{MatchedPath, Request, State};
use axum::http::{Method, StatusCode, header};
use axum::response::{IntoResponse, Response};
use axum::routing::get;
use axum::{
    Json, Router,
    middleware::{self, Next},
};
use serde_json::json;
use sqlx::MySqlPool;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;
use tower::{Layer, ServiceExt, service_fn};
use tower_http::compression::CompressionLayer;
use tower_http::limit::RequestBodyLimitLayer;
use tower_http::services::{ServeDir, ServeFile};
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
        .merge(public_pages::router())
        .merge(tenants::router())
        .merge(auth::router())
        .merge(google_auth::router())
        .merge(google_drive::router())
        .merge(classrooms::router())
        .merge(roadmaps::router())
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

    // Explicitly block removed legacy EasyCheck routes & unknown /api/* from SPA fallback (IT-EC-01)
    router = router
        .route("/api/{*rest}", axum::routing::any(not_found_handler))
        .route("/portal", axum::routing::any(not_found_handler))
        .route("/portal/{*rest}", axum::routing::any(not_found_handler))
        .route("/auth/google/link", axum::routing::any(not_found_handler))
        .route("/diem-danh", axum::routing::any(not_found_handler))
        .route("/hoc-phi", axum::routing::any(not_found_handler))
        .route("/phu-huynh", axum::routing::any(not_found_handler))
        .route(
            "/easyconnect-va-easycheck",
            axum::routing::any(not_found_handler),
        );

    // Serve built Vue 3 SPA from frontend/dist with index.html fallback when available
    let dist_dir = PathBuf::from(&state.config.frontend_dist_dir);
    let index_html = dist_dir.join("index.html");
    if index_html.is_file() {
        let spa_service = ServeDir::new(dist_dir).fallback(ServeFile::new(index_html));
        router = router.fallback_service(spa_service);
    }

    router
        .layer(middleware::from_fn_with_state(
            state.clone(),
            home_markdown_negotiation,
        ))
        .layer(middleware::from_fn(auth::session_sliding_middleware))
        .layer(middleware::from_fn(auth_rate_limit))
        .layer(middleware::from_fn_with_state(state.clone(), gateway_auth))
        .layer(middleware::from_fn_with_state(
            state.clone(),
            metrics_middleware,
        ))
        .layer(middleware::from_fn(security_headers))
        .layer(CompressionLayer::new())
        .layer(middleware::from_fn(request_limits))
        .layer(
            TraceLayer::new_for_http().make_span_with(|request: &Request| {
                let route = request
                    .extensions()
                    .get::<MatchedPath>()
                    .map_or("unmatched", MatchedPath::as_str);
                tracing::debug_span!("http_request", method = %request.method(), route)
            }),
        )
        .with_state(state)
}

async fn home_markdown_negotiation(
    State(state): State<AppState>,
    request: Request,
    next: Next,
) -> Response {
    if request.method() == Method::GET && request.uri().path() == "/" {
        let accept = request
            .headers()
            .get(header::ACCEPT)
            .and_then(|value| value.to_str().ok());
        if public_pages::prefers_markdown_accept(accept) {
            return public_pages::home_markdown_response(&state.config.app_url);
        }
        let mut response = next.run(request).await;
        response
            .headers_mut()
            .append(header::VARY, header::HeaderValue::from_static("Accept"));
        return response;
    }
    next.run(request).await
}

async fn request_limits(request: Request, next: Next) -> Response {
    let upload = request.method() == Method::POST
        && request
            .extensions()
            .get::<MatchedPath>()
            .is_some_and(|path| path.as_str() == "/api/v1/classes/{class}/feed")
        && request
            .headers()
            .get(header::CONTENT_TYPE)
            .and_then(|value| value.to_str().ok())
            .is_some_and(|value| value.starts_with("multipart/form-data"));
    let (limit, seconds) = if upload {
        (resources::FEED_UPLOAD_LIMIT, 600)
    } else {
        (52 * 1024 * 1024, 30)
    };
    let handler = service_fn(move |request: Request<_>| {
        let next = next.clone();
        async move {
            Ok::<_, std::convert::Infallible>(next.run(request.map(axum::body::Body::new)).await)
        }
    });
    let response = tokio::time::timeout(
        Duration::from_secs(seconds),
        RequestBodyLimitLayer::new(limit)
            .layer(handler)
            .oneshot(request),
    )
    .await;
    match response {
        Ok(Ok(response)) => response.into_response(),
        Ok(Err(impossible)) => match impossible {},
        Err(_) => StatusCode::REQUEST_TIMEOUT.into_response(),
    }
}

async fn not_found_handler() -> impl IntoResponse {
    (
        StatusCode::NOT_FOUND,
        Json(json!({
            "status": "error",
            "code": "NOT_FOUND",
            "message": "Không tìm thấy tài nguyên yêu cầu."
        })),
    )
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

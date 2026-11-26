use crate::app::AppState;
use axum::extract::{Request, State};
use axum::http::HeaderValue;
use axum::middleware::Next;
use axum::response::Response;
use std::sync::atomic::Ordering;

/// Attach defense-in-depth security headers and `X-Robots-Tag: noindex, nofollow` on private routes.
pub async fn security_headers(req: Request, next: Next) -> Response {
    let path = req.uri().path().to_string();
    let is_private = path.starts_with("/api/")
        || path.starts_with("/teacher")
        || path.starts_with("/student")
        || path.starts_with("/admin")
        || path.starts_with("/account")
        || path.starts_with("/learning")
        || path.starts_with("/metrics");

    let mut res = next.run(req).await;
    let headers = res.headers_mut();
    headers.insert(
        "x-content-type-options",
        HeaderValue::from_static("nosniff"),
    );
    headers.insert("x-frame-options", HeaderValue::from_static("SAMEORIGIN"));
    headers.insert(
        "referrer-policy",
        HeaderValue::from_static("strict-origin-when-cross-origin"),
    );
    headers.insert(
        "permissions-policy",
        HeaderValue::from_static("camera=(), microphone=(), geolocation=()"),
    );

    if is_private {
        headers.insert(
            "x-robots-tag",
            HeaderValue::from_static("noindex, nofollow, noarchive"),
        );
    }

    res
}

/// Track active requests, total requests, and 5xx counters without PII labels.
pub async fn metrics_middleware(
    State(state): State<AppState>,
    req: Request,
    next: Next,
) -> Response {
    state
        .metrics
        .http_requests_total
        .fetch_add(1, Ordering::Relaxed);
    state
        .metrics
        .http_active_requests
        .fetch_add(1, Ordering::Relaxed);

    let res = next.run(req).await;

    state
        .metrics
        .http_active_requests
        .fetch_sub(1, Ordering::Relaxed);
    if res.status().is_server_error() {
        state
            .metrics
            .http_errors_5xx_total
            .fetch_add(1, Ordering::Relaxed);
    }

    res
}

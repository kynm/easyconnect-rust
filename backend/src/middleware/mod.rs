use crate::app::AppState;
use crate::error::AppError;
use axum::extract::{Request, State};
use axum::http::{HeaderValue, Method, header};
use axum::middleware::Next;
use axum::response::{IntoResponse, Response};
use std::collections::HashMap;
use std::sync::atomic::Ordering;
use std::sync::{Mutex, OnceLock};
use std::time::{Duration, Instant};
use subtle::ConstantTimeEq;

static LOGIN_BUCKETS: OnceLock<Mutex<HashMap<String, Vec<Instant>>>> = OnceLock::new();

/// Rate-limit `POST /api/v1/auth/login` to 5 failed attempts per client IP per 10 minutes.
pub async fn auth_rate_limit(req: Request, next: Next) -> Response {
    if req.method() == Method::POST && req.uri().path() == "/api/v1/auth/login" {
        let client_key = req
            .headers()
            .get("x-forwarded-for")
            .and_then(|v| v.to_str().ok())
            .and_then(|s| s.split(',').next())
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty())
            .unwrap_or_else(|| "local".to_string());

        let now = Instant::now();
        let window = Duration::from_secs(600);
        let buckets = LOGIN_BUCKETS.get_or_init(|| Mutex::new(HashMap::new()));
        if let Ok(mut map) = buckets.lock() {
            let entry = map.entry(client_key.clone()).or_default();
            entry.retain(|t| now.duration_since(*t) < window);
            if entry.len() >= 5 {
                return AppError::TooManyRequests.into_response();
            }
        }

        let res = next.run(req).await;
        if let Ok(mut map) = buckets.lock() {
            if res.status().is_success() {
                map.remove(&client_key);
            } else {
                let entry = map.entry(client_key).or_default();
                entry.retain(|t| now.duration_since(*t) < window);
                entry.push(now);
            }
        }
        return res;
    }
    next.run(req).await
}

/// Attach defense-in-depth security headers and `X-Robots-Tag: noindex, nofollow` on private routes.
pub async fn security_headers(req: Request, next: Next) -> Response {
    let path = req.uri().path().to_string();
    let has_link_token = path.starts_with("/j/")
        || path == "/reset-password"
        || path.starts_with("/reset-password/");
    let is_private = has_link_token
        || path.starts_with("/api/")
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

    if has_link_token {
        headers.insert(
            header::CACHE_CONTROL,
            HeaderValue::from_static("private, no-store"),
        );
        headers.insert("referrer-policy", HeaderValue::from_static("no-referrer"));
    }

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

/// Require `X-Gateway-Secret` when `GATEWAY_SHARED_SECRET` is configured, preventing direct origin bypass.
pub async fn gateway_auth(State(state): State<AppState>, req: Request, next: Next) -> Response {
    let Some(expected) = state.config.gateway_shared_secret.as_deref() else {
        return next.run(req).await;
    };

    let path = req.uri().path();
    let is_local_probe = matches!(path, "/health/live" | "/health/ready" | "/up" | "/metrics")
        && !req.headers().contains_key("cf-ray");
    if is_local_probe {
        return next.run(req).await;
    }

    let provided = req
        .headers()
        .get("x-gateway-secret")
        .and_then(|v| v.to_str().ok())
        .unwrap_or("");

    let valid = provided.len() == expected.len()
        && bool::from(provided.as_bytes().ct_eq(expected.as_bytes()));
    if !valid {
        return AppError::Forbidden("Direct origin access is forbidden.".to_string())
            .into_response();
    }

    next.run(req).await
}

#![allow(clippy::unwrap_used, clippy::expect_used)]

use axum::body::Body;
use axum::http::{Method, Request, StatusCode, header};
use easyconnect_server::app::{AppState, build_router};
use easyconnect_server::config::AppConfig;
use easyconnect_server::database;
use easyconnect_server::shared::AppMetrics;
use http_body_util::BodyExt;
use serde_json::{Value, json};
use std::sync::Arc;
use tower::ServiceExt;

async fn setup_app() -> Option<axum::Router> {
    let db_url = std::env::var("DATABASE_URL")
        .unwrap_or_else(|_| "mysql://root:@127.0.0.1:3306/easyconnect_rust_staging".to_string());
    let config = Arc::new(AppConfig::for_testing(db_url));
    let db = database::create_pool(&config).await.ok()?;
    database::run_migrations(&db).await.ok()?;
    Some(build_router(AppState {
        config,
        db,
        metrics: Arc::new(AppMetrics::default()),
    }))
}

async fn read_json(resp: axum::response::Response) -> Value {
    let bytes = resp.into_body().collect().await.unwrap().to_bytes();
    serde_json::from_slice(&bytes).unwrap_or(Value::Null)
}

#[tokio::test]
async fn health_metrics_and_easycheck_removed() {
    let Some(app) = setup_app().await else {
        eprintln!("SKIPPING MySQL integration test (staging DB unavailable)");
        return;
    };

    // 1. Health & readiness
    let res = app
        .clone()
        .oneshot(
            Request::builder()
                .uri("/health/live")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::OK);

    let res = app
        .clone()
        .oneshot(
            Request::builder()
                .uri("/health/ready")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::OK);

    // 2. Metrics (Prometheus format, noindex header)
    let res = app
        .clone()
        .oneshot(
            Request::builder()
                .uri("/metrics")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::OK);
    assert!(res.headers().get("x-robots-tag").is_some());

    // 3. EasyCheck legacy endpoints MUST return 404
    for removed in [
        "/api/v1/attendance",
        "/auth/google/link",
        "/portal/connect.html",
        "/diem-danh",
        "/hoc-phi",
        "/phu-huynh",
        "/easyconnect-va-easycheck",
    ] {
        let res = app
            .clone()
            .oneshot(Request::builder().uri(removed).body(Body::empty()).unwrap())
            .await
            .unwrap();
        assert_eq!(
            res.status(),
            StatusCode::NOT_FOUND,
            "legacy EasyCheck route {removed} must be 404"
        );
    }
}

#[tokio::test]
async fn auth_classroom_idor_and_logout_lifecycle() {
    let Some(app) = setup_app().await else {
        eprintln!("SKIPPING MySQL integration test (staging DB unavailable)");
        return;
    };

    let suffix = ulid::Ulid::new().to_string().to_ascii_lowercase();
    let teacher_user = format!("tch_{}", &suffix[18..]);
    let student_user = format!("stu_{}", &suffix[18..]);

    // 1. Register Teacher
    let res = app
        .clone()
        .oneshot(
            Request::builder()
                .method(Method::POST)
                .uri("/api/v1/auth/register")
                .header(header::CONTENT_TYPE, "application/json")
                .body(Body::from(
                    json!({
                        "name": "Cô Minh Test",
                        "username": teacher_user,
                        "password": "StrongPassword@2026",
                        "role": "TEACHER"
                    })
                    .to_string(),
                ))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::OK);

    let set_cookie = res
        .headers()
        .get(header::SET_COOKIE)
        .expect("session cookie")
        .to_str()
        .unwrap()
        .to_string();
    assert!(set_cookie.contains("HttpOnly"));
    assert!(!set_cookie.contains("Domain=.easycheck.io.vn"));
    let teacher_cookie = set_cookie.split(';').next().unwrap().to_string();

    let body = read_json(res).await;
    assert_eq!(body["status"], "success");
    assert!(body["data"]["recovery_code"].as_str().unwrap().len() == 48);
    assert!(
        body["data"]["user"]["id"].is_null(),
        "must not expose internal id"
    );

    // 2. Teacher creates classroom
    let res = app
        .clone()
        .oneshot(
            Request::builder()
                .method(Method::POST)
                .uri("/api/v1/classes")
                .header(header::CONTENT_TYPE, "application/json")
                .header(header::COOKIE, &teacher_cookie)
                .body(Body::from(
                    json!({
                        "name": "Toán 10A Rust",
                        "subject": "Toán",
                        "grade": "10",
                        "join_policy": "AUTO_APPROVE"
                    })
                    .to_string(),
                ))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::OK);
    let cls_body = read_json(res).await;
    let class_pub = cls_body["data"]["public_id"].as_str().unwrap().to_string();
    let class_code = cls_body["data"]["class_code"].as_str().unwrap().to_string();
    assert_eq!(class_pub.len(), 26);
    assert_eq!(class_code.len(), 6);
    assert!(cls_body["data"]["id"].is_null());

    // 3. Register Student & Join class via code
    let res = app
        .clone()
        .oneshot(
            Request::builder()
                .method(Method::POST)
                .uri("/api/v1/auth/register")
                .header(header::CONTENT_TYPE, "application/json")
                .body(Body::from(
                    json!({
                        "name": "Em An Test",
                        "username": student_user,
                        "password": "StudentPass@2026",
                        "role": "STUDENT"
                    })
                    .to_string(),
                ))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::OK);
    let student_cookie = res
        .headers()
        .get(header::SET_COOKIE)
        .unwrap()
        .to_str()
        .unwrap()
        .split(';')
        .next()
        .unwrap()
        .to_string();

    let res = app
        .clone()
        .oneshot(
            Request::builder()
                .method(Method::POST)
                .uri("/api/v1/classes/join")
                .header(header::CONTENT_TYPE, "application/json")
                .header(header::COOKIE, &student_cookie)
                .body(Body::from(json!({ "class_code": class_code }).to_string()))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::OK);
    let join_body = read_json(res).await;
    assert_eq!(join_body["data"]["membership_status"], "ACTIVE");

    // 4. IDOR check: Student MUST be forbidden from reading teacher member roster
    let res = app
        .clone()
        .oneshot(
            Request::builder()
                .uri(format!("/api/v1/classes/{class_pub}/members"))
                .header(header::COOKIE, &student_cookie)
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::FORBIDDEN);

    // 5. Teacher CAN read member roster (ULID-only)
    let res = app
        .clone()
        .oneshot(
            Request::builder()
                .uri(format!("/api/v1/classes/{class_pub}/members"))
                .header(header::COOKIE, &teacher_cookie)
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::OK);
    let roster = read_json(res).await;
    assert_eq!(roster["data"].as_array().unwrap().len(), 2);

    // 6. Logout revokes session
    let res = app
        .clone()
        .oneshot(
            Request::builder()
                .method(Method::POST)
                .uri("/api/v1/auth/logout")
                .header(header::COOKIE, &teacher_cookie)
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::OK);

    let res = app
        .clone()
        .oneshot(
            Request::builder()
                .uri("/api/v1/me")
                .header(header::COOKIE, &teacher_cookie)
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::UNAUTHORIZED);
}

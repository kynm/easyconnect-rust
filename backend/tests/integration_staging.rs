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
    setup_app_with_db().await.map(|(app, _)| app)
}

async fn setup_app_with_db() -> Option<(axum::Router, sqlx::MySqlPool)> {
    let _ = tracing_subscriber::fmt().with_test_writer().try_init();
    let db_url = std::env::var("DATABASE_URL")
        .unwrap_or_else(|_| "mysql://root:@127.0.0.1:3306/easyconnect_rust_staging".to_string());
    let config = Arc::new(AppConfig::for_testing(db_url));
    let db = database::create_pool(&config).await.ok()?;
    database::run_migrations(&db).await.ok()?;
    let app = build_router(AppState {
        config,
        db: db.clone(),
        metrics: Arc::new(AppMetrics::default()),
    });
    Some((app, db))
}

async fn read_json(resp: axum::response::Response) -> Value {
    let bytes = resp.into_body().collect().await.unwrap().to_bytes();
    serde_json::from_slice(&bytes).unwrap_or(Value::Null)
}

async fn assignment_request(
    app: &axum::Router,
    method: Method,
    path: &str,
    cookie: &str,
    payload: Value,
    expected: StatusCode,
) -> Value {
    let response = app
        .clone()
        .oneshot(
            Request::builder()
                .method(method)
                .uri(path)
                .header(header::COOKIE, cookie)
                .header(header::CONTENT_TYPE, "application/json")
                .body(Body::from(payload.to_string()))
                .unwrap(),
        )
        .await
        .unwrap();
    let diagnostic = if path.starts_with("/api/classes/") {
        "/api/classes/{token}/join"
    } else {
        path
    };
    assert_eq!(response.status(), expected, "{diagnostic}");
    read_json(response).await["data"].clone()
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

    let manifest = app
        .clone()
        .oneshot(
            Request::builder()
                .uri("/manifest.webmanifest")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(manifest.status(), StatusCode::OK);
    let body = read_json(manifest).await;
    assert_eq!(body["id"], "/");
    assert_eq!(body["start_url"], "/app");

    // Treat invitation and password reset tokens as sensitive even in SPA navigations.
    for path in ["/j/test-link", "/reset-password/test-link"] {
        let res = app
            .clone()
            .oneshot(Request::builder().uri(path).body(Body::empty()).unwrap())
            .await
            .unwrap();
        assert_eq!(res.headers()["cache-control"], "private, no-store");
        assert_eq!(res.headers()["referrer-policy"], "no-referrer");
        assert_eq!(
            res.headers()["x-robots-tag"],
            "noindex, nofollow, noarchive"
        );
    }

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
                        "join_policy": "REQUIRE_APPROVAL"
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
    assert_eq!(join_body["data"]["membership_status"], "PENDING");
    let queue = assignment_request(
        &app,
        Method::GET,
        &format!("/api/v1/classes/{class_pub}/join-requests"),
        &teacher_cookie,
        Value::Null,
        StatusCode::OK,
    )
    .await;
    let pending = queue.as_array().unwrap();
    assert_eq!(pending.len(), 1);
    assert_eq!(pending[0]["status"], "PENDING");
    assert_eq!(pending[0]["public_id"], pending[0]["user_public_id"]);
    let request_id = pending[0]["public_id"].as_str().unwrap();
    assignment_request(
        &app,
        Method::POST,
        &format!("/api/v1/classes/{class_pub}/join-requests/{request_id}/approve"),
        &teacher_cookie,
        json!({}),
        StatusCode::OK,
    )
    .await;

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

    // Teacher publishes homework to a selected student, then grades the text submission.
    let assigned_student = roster["data"]
        .as_array()
        .unwrap()
        .iter()
        .find(|member| member["role"] == "STUDENT")
        .unwrap()["user_public_id"]
        .clone();
    let homework = assignment_request(
        &app,
        Method::POST,
        "/api/v1/assignments",
        &teacher_cookie,
        json!({"title":"Bài tập kiểm thử", "submission_type":"TEXT"}),
        StatusCode::OK,
    )
    .await;
    let assignment_id = homework["public_id"].as_str().unwrap();
    let publish_path = format!("/api/v1/assignments/{assignment_id}/publications");
    let publication_settings = json!({
        "class_public_id": class_pub, "assignment_scope": "selected",
        "student_public_ids": [assigned_student], "allow_resubmit": false
    });
    assignment_request(
        &app,
        Method::POST,
        &publish_path,
        &student_cookie,
        publication_settings.clone(),
        StatusCode::FORBIDDEN,
    )
    .await;
    let publication = assignment_request(
        &app,
        Method::POST,
        &publish_path,
        &teacher_cookie,
        publication_settings.clone(),
        StatusCode::OK,
    )
    .await;
    let publication_id = publication["public_id"].as_str().unwrap();
    let repeated = assignment_request(
        &app,
        Method::POST,
        &publish_path,
        &teacher_cookie,
        publication_settings,
        StatusCode::OK,
    )
    .await;
    assert_eq!(repeated["public_id"], publication_id);
    let visible = assignment_request(
        &app,
        Method::GET,
        "/api/v1/learning/assignments",
        &student_cookie,
        Value::Null,
        StatusCode::OK,
    )
    .await;
    assert!(
        visible
            .as_array()
            .unwrap()
            .iter()
            .any(|row| row["public_id"] == publication_id)
    );
    let submit_path = format!("/api/v1/submissions/{publication_id}");
    let submitted = assignment_request(
        &app,
        Method::POST,
        &submit_path,
        &student_cookie,
        json!({"content":"Bài làm thử"}),
        StatusCode::OK,
    )
    .await;
    assignment_request(
        &app,
        Method::POST,
        &submit_path,
        &student_cookie,
        json!({"content":"Nộp lại"}),
        StatusCode::FORBIDDEN,
    )
    .await;
    let submissions_path = format!("/api/v1/assignment-publications/{publication_id}/submissions");
    assignment_request(
        &app,
        Method::GET,
        &submissions_path,
        &student_cookie,
        Value::Null,
        StatusCode::FORBIDDEN,
    )
    .await;
    let submissions = assignment_request(
        &app,
        Method::GET,
        &submissions_path,
        &teacher_cookie,
        Value::Null,
        StatusCode::OK,
    )
    .await;
    assert_eq!(submissions[0]["content"], "Bài làm thử");
    let submission_id = submitted["public_id"].as_str().unwrap();
    assignment_request(
        &app,
        Method::POST,
        &format!("/api/v1/submissions/{submission_id}/grade"),
        &teacher_cookie,
        json!({"score":"8.50", "feedback":"Đạt"}),
        StatusCode::OK,
    )
    .await;
    let graded = assignment_request(
        &app,
        Method::GET,
        "/api/v1/learning/assignments",
        &student_cookie,
        Value::Null,
        StatusCode::OK,
    )
    .await;
    assert_eq!(
        graded
            .as_array()
            .unwrap()
            .iter()
            .find(|row| row["public_id"] == publication_id)
            .unwrap()["score"],
        "8.50"
    );

    // A link awaiting approval uses a separate request row and appears just once.
    let invited_class = assignment_request(
        &app,
        Method::POST,
        "/api/v1/classes",
        &teacher_cookie,
        json!({"name":"Lớp mời kiểm thử", "join_policy":"REQUIRE_APPROVAL"}),
        StatusCode::OK,
    )
    .await;
    let invited_class_id = invited_class["public_id"].as_str().unwrap();
    let invite = assignment_request(
        &app,
        Method::POST,
        &format!("/api/v1/classes/{invited_class_id}/invite/regenerate"),
        &teacher_cookie,
        json!({"approval_mode":"REQUIRE_APPROVAL"}),
        StatusCode::OK,
    )
    .await;
    let token = invite["token"].as_str().unwrap();
    for _ in 0..2 {
        let joined = assignment_request(
            &app,
            Method::POST,
            &format!("/api/classes/{token}/join"),
            &student_cookie,
            json!({}),
            StatusCode::OK,
        )
        .await;
        assert_eq!(joined["membership_status"], "PENDING");
    }
    let invite_queue = assignment_request(
        &app,
        Method::GET,
        &format!("/api/v1/classes/{invited_class_id}/join-requests"),
        &teacher_cookie,
        Value::Null,
        StatusCode::OK,
    )
    .await;
    assert_eq!(invite_queue.as_array().unwrap().len(), 1);
    assert_ne!(
        invite_queue[0]["public_id"],
        invite_queue[0]["user_public_id"]
    );
    let invite_request_id = invite_queue[0]["public_id"].as_str().unwrap();
    assignment_request(
        &app,
        Method::POST,
        &format!("/api/v1/classes/{invited_class_id}/join-requests/{invite_request_id}/reject"),
        &teacher_cookie,
        json!({}),
        StatusCode::OK,
    )
    .await;
    assignment_request(
        &app,
        Method::POST,
        "/api/v1/classes/join",
        &student_cookie,
        json!({"class_code":invited_class["class_code"]}),
        StatusCode::FORBIDDEN,
    )
    .await;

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

#[tokio::test]
async fn login_rate_limit_and_open_join_policy_regression() {
    let Some(app) = setup_app().await else {
        eprintln!("SKIPPING MySQL integration test (staging DB unavailable)");
        return;
    };

    // 1. Login rate limiter: 6th request from same X-Forwarded-For IP within 10m returns 429
    let unique_ip = format!("198.51.100.{}", ulid::Ulid::new().0 % 200 + 1);
    let mut last_status = StatusCode::OK;
    for _ in 0..6 {
        let res = app
            .clone()
            .oneshot(
                Request::builder()
                    .method(Method::POST)
                    .uri("/api/v1/auth/login")
                    .header(header::CONTENT_TYPE, "application/json")
                    .header("x-forwarded-for", &unique_ip)
                    .body(Body::from(
                        json!({
                            "identifier": "nonexistent_rate_limit_user",
                            "password": "WrongPassword123!"
                        })
                        .to_string(),
                    ))
                    .unwrap(),
            )
            .await
            .unwrap();
        last_status = res.status();
    }
    assert_eq!(last_status, StatusCode::TOO_MANY_REQUESTS);

    // 2. Legacy OPEN join_policy creates ACTIVE membership immediately
    let suffix = ulid::Ulid::new().to_string().to_ascii_lowercase();
    let teacher_user = format!("tch_op_{}", &suffix[20..]);
    let student_user = format!("stu_op_{}", &suffix[20..]);

    let res = app
        .clone()
        .oneshot(
            Request::builder()
                .method(Method::POST)
                .uri("/api/v1/auth/register")
                .header(header::CONTENT_TYPE, "application/json")
                .body(Body::from(
                    json!({
                        "name": "GV Open Policy",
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
    let teacher_cookie = res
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
                .uri("/api/v1/classes")
                .header(header::CONTENT_TYPE, "application/json")
                .header(header::COOKIE, &teacher_cookie)
                .body(Body::from(
                    json!({
                        "name": "Lớp OPEN Legacy",
                        "join_policy": "OPEN"
                    })
                    .to_string(),
                ))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::OK);
    let cls_body = read_json(res).await;
    let class_code = cls_body["data"]["class_code"].as_str().unwrap().to_string();

    let res = app
        .clone()
        .oneshot(
            Request::builder()
                .method(Method::POST)
                .uri("/api/v1/auth/register")
                .header(header::CONTENT_TYPE, "application/json")
                .body(Body::from(
                    json!({
                        "name": "HS Open Policy",
                        "username": student_user,
                        "password": "StrongPassword@2026",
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
}

#[tokio::test]
async fn full_exam_lifecycle_score_adjust_roadmap_and_seo() {
    let Some((app, db)) = setup_app_with_db().await else {
        eprintln!("SKIPPING MySQL integration test (staging DB unavailable)");
        return;
    };

    // 1. Verify standalone SEO endpoints contain zero EasyCheck links
    for (uri, forbidden) in [
        ("/robots.txt", "easycheck-va-easycheck"),
        ("/sitemap.xml", "/diem-danh"),
        ("/llms.txt", "api.easycheck.io.vn"),
    ] {
        let res = app
            .clone()
            .oneshot(Request::builder().uri(uri).body(Body::empty()).unwrap())
            .await
            .unwrap();
        assert_eq!(res.status(), StatusCode::OK);
        let bytes = res.into_body().collect().await.unwrap().to_bytes();
        let text = String::from_utf8_lossy(&bytes);
        assert!(
            !text.contains(forbidden),
            "{uri} must not reference legacy EasyCheck ({forbidden})"
        );
    }

    // 2. Register teacher + student, create class, enroll student
    let suffix = ulid::Ulid::new().to_string().to_ascii_lowercase();
    let teacher_user = format!("exm_t_{}", &suffix[18..]);
    let student_user = format!("exm_s_{}", &suffix[18..]);

    let res = app
        .clone()
        .oneshot(
            Request::builder()
                .method(Method::POST)
                .uri("/api/v1/auth/register")
                .header(header::CONTENT_TYPE, "application/json")
                .body(Body::from(
                    json!({
                        "name": "Thầy Kiểm Thử",
                        "username": teacher_user,
                        "password": "ExamTeacher@2026",
                        "role": "TEACHER"
                    })
                    .to_string(),
                ))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::OK);
    let teacher_cookie = res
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
                .uri("/api/v1/classes")
                .header(header::CONTENT_TYPE, "application/json")
                .header(header::COOKIE, &teacher_cookie)
                .body(Body::from(
                    json!({ "name": "Lớp Khảo Thí Rust", "join_policy": "AUTO_APPROVE" })
                        .to_string(),
                ))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::OK);
    let cls = read_json(res).await;
    let class_pub = cls["data"]["public_id"].as_str().unwrap().to_string();
    let class_code = cls["data"]["class_code"].as_str().unwrap().to_string();

    let res = app
        .clone()
        .oneshot(
            Request::builder()
                .method(Method::POST)
                .uri("/api/v1/auth/register")
                .header(header::CONTENT_TYPE, "application/json")
                .body(Body::from(
                    json!({
                        "name": "Học Sinh Thi",
                        "username": student_user,
                        "password": "ExamStudent@2026",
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

    // 3. Teacher creates question + quiz + assigns to class
    let res = app
        .clone()
        .oneshot(
            Request::builder()
                .method(Method::POST)
                .uri("/api/v1/questions")
                .header(header::CONTENT_TYPE, "application/json")
                .header(header::COOKIE, &teacher_cookie)
                .body(Body::from(
                    json!({
                        "question_type": "SINGLE_CHOICE",
                        "content": "2 + 2 = ?",
                        "default_score": "5.00",
                        "options": [
                            { "content": "3", "is_correct": false },
                            { "content": "4", "is_correct": true }
                        ]
                    })
                    .to_string(),
                ))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::OK);
    let q_pub = read_json(res).await["data"]["public_id"]
        .as_str()
        .unwrap()
        .to_string();

    let res = app
        .clone()
        .oneshot(
            Request::builder()
                .method(Method::POST)
                .uri("/api/v1/quizzes")
                .header(header::CONTENT_TYPE, "application/json")
                .header(header::COOKIE, &teacher_cookie)
                .body(Body::from(
                    json!({
                        "title": "Kiểm tra Toán 15 phút",
                        "default_duration": 15,
                        "question_public_ids": [q_pub]
                    })
                    .to_string(),
                ))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::OK);
    let quiz_pub = read_json(res).await["data"]["public_id"]
        .as_str()
        .unwrap()
        .to_string();

    let res = app
        .clone()
        .oneshot(
            Request::builder()
                .method(Method::POST)
                .uri("/api/v1/quiz-assignments")
                .header(header::CONTENT_TYPE, "application/json")
                .header(header::COOKIE, &teacher_cookie)
                .body(Body::from(
                    json!({
                        "quiz_public_id": quiz_pub,
                        "class_public_id": class_pub,
                        "duration_minutes": 15,
                        "attempt_limit": 1
                    })
                    .to_string(),
                ))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::OK);
    let assign_pub = read_json(res).await["data"]["assignment_public_id"]
        .as_str()
        .unwrap()
        .to_string();

    // The class listing must surface both new and migrated quiz assignments.
    for (stored_status, visible) in [("PUBLISHED", true), ("CLOSED", false), ("ACTIVE", true)] {
        sqlx::query("UPDATE quiz_assignments SET status = ? WHERE public_id = ?")
            .bind(stored_status)
            .bind(&assign_pub)
            .execute(&db)
            .await
            .unwrap();
        let response = app
            .clone()
            .oneshot(
                Request::builder()
                    .uri(format!(
                        "/api/v1/quiz-assignments?class_public_id={class_pub}"
                    ))
                    .header(header::COOKIE, &student_cookie)
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::OK);
        let body = read_json(response).await;
        let listed = body["data"]
            .as_array()
            .unwrap()
            .iter()
            .any(|assignment| assignment["public_id"] == assign_pub);
        assert_eq!(listed, visible, "student list for {stored_status}");
    }

    // EC-QUIZ-006: Cannot delete an assigned quiz
    let res = app
        .clone()
        .oneshot(
            Request::builder()
                .method(Method::DELETE)
                .uri(format!("/api/v1/quizzes/{quiz_pub}"))
                .header(header::COOKIE, &teacher_cookie)
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::CONFLICT);

    // 4. Student starts attempt -> verify ZERO `is_correct` leakage (EC-QUIZ-003)
    let res = app
        .clone()
        .oneshot(
            Request::builder()
                .method(Method::POST)
                .uri(format!("/api/v1/attempts/start/{assign_pub}"))
                .header(header::COOKIE, &student_cookie)
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::OK);
    let start_body = read_json(res).await;
    let attempt_pub = start_body["data"]["attempt_public_id"]
        .as_str()
        .unwrap()
        .to_string();
    let opts = start_body["data"]["questions"][0]["options"]
        .as_array()
        .unwrap();
    assert_eq!(opts.len(), 2);
    for opt in opts {
        assert!(opt.get("id").is_none());
        assert!(easyconnect_server::shared::is_valid_public_id(
            opt["public_id"].as_str().unwrap()
        ));
        assert!(
            opt.get("is_correct").is_none(),
            "EC-QUIZ-003 violation: is_correct leaked during active attempt!"
        );
    }
    let correct_opt_id = opts.iter().find(|o| o["content"] == "4").unwrap()["public_id"]
        .as_str()
        .unwrap();
    assignment_request(
        &app,
        Method::POST,
        &format!("/api/v1/attempts/{attempt_pub}/answers"),
        &student_cookie,
        json!({"display_order": 1, "student_answer": easyconnect_server::shared::new_public_id()}),
        StatusCode::UNPROCESSABLE_ENTITY,
    )
    .await;

    // 5. Student autosaves answer & submits -> verifies exact 5.00 score + idempotent re-submit
    let res = app
        .clone()
        .oneshot(
            Request::builder()
                .method(Method::POST)
                .uri(format!("/api/v1/attempts/{attempt_pub}/answers"))
                .header(header::CONTENT_TYPE, "application/json")
                .header(header::COOKIE, &student_cookie)
                .body(Body::from(
                    json!({ "display_order": 1, "student_answer": correct_opt_id }).to_string(),
                ))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::OK);

    let resumed = assignment_request(
        &app,
        Method::POST,
        &format!("/api/v1/attempts/start/{assign_pub}"),
        &student_cookie,
        Value::Null,
        StatusCode::OK,
    )
    .await;
    assert_eq!(resumed["attempt_public_id"], attempt_pub);
    assert_eq!(resumed["expires_at"], start_body["data"]["expires_at"]);
    assert_eq!(resumed["questions"][0]["student_answer"], correct_opt_id);
    assert_eq!(resumed["questions"][0]["options"], json!(opts));

    let res = app
        .clone()
        .oneshot(
            Request::builder()
                .method(Method::POST)
                .uri(format!("/api/v1/attempts/{attempt_pub}/submit"))
                .header(header::COOKIE, &student_cookie)
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::OK);
    let submit_body = read_json(res).await;
    assert_eq!(submit_body["data"]["status"], "SUBMITTED");
    assert_eq!(submit_body["data"]["final_score"], "5.00");

    // Idempotent second submit returns same result without error or double-grading
    let res = app
        .clone()
        .oneshot(
            Request::builder()
                .method(Method::POST)
                .uri(format!("/api/v1/attempts/{attempt_pub}/submit"))
                .header(header::COOKIE, &student_cookie)
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::OK);
    assert_eq!(read_json(res).await["data"]["final_score"], "5.00");

    let review_path = format!("/api/v1/attempts/{attempt_pub}/review");
    let result = assignment_request(
        &app,
        Method::GET,
        &review_path,
        &student_cookie,
        Value::Null,
        StatusCode::OK,
    )
    .await;
    assert_eq!(result["final_score"], "5.00");
    assert_eq!(result["questions"][0]["awarded_score"], "5.00");

    sqlx::query(
        "UPDATE quiz_assignments SET show_score_policy = 'AFTER_CLOSE',
                show_answer_policy = 'AFTER_CLOSE', close_at = NOW() + INTERVAL 1 HOUR
         WHERE public_id = ?",
    )
    .bind(&assign_pub)
    .execute(&db)
    .await
    .unwrap();
    let waiting = assignment_request(
        &app,
        Method::GET,
        &review_path,
        &student_cookie,
        Value::Null,
        StatusCode::OK,
    )
    .await;
    assert!(waiting["final_score"].is_null());
    assert_eq!(waiting["show_answers"], false);
    assert!(waiting["questions"][0]["awarded_score"].is_null());
    assert_eq!(waiting["questions"][0]["student_answer"], correct_opt_id);
    assert_eq!(waiting["questions"][0]["options"], json!(opts));
    assert!(
        waiting["questions"][0]["options"][0]
            .get("is_correct")
            .is_none()
    );
    let repeated_submit = assignment_request(
        &app,
        Method::POST,
        &format!("/api/v1/attempts/{attempt_pub}/submit"),
        &student_cookie,
        Value::Null,
        StatusCode::OK,
    )
    .await;
    assert!(repeated_submit["final_score"].is_null());
    let history = assignment_request(
        &app,
        Method::GET,
        "/api/v1/attempts",
        &student_cookie,
        Value::Null,
        StatusCode::OK,
    )
    .await;
    assert_eq!(history[0]["public_id"], attempt_pub);
    assert!(history[0]["final_score"].is_null());
    let dashboard_results = assignment_request(
        &app,
        Method::GET,
        "/api/v1/learning/results",
        &student_cookie,
        Value::Null,
        StatusCode::OK,
    )
    .await;
    assert_eq!(
        dashboard_results["quiz_attempts"][0]["attempt_public_id"],
        attempt_pub
    );
    assert!(dashboard_results["quiz_attempts"][0]["final_score"].is_null());

    sqlx::query(
        "UPDATE quiz_assignments SET close_at = NOW() - INTERVAL 1 MINUTE WHERE public_id = ?",
    )
    .bind(&assign_pub)
    .execute(&db)
    .await
    .unwrap();
    let released = assignment_request(
        &app,
        Method::GET,
        &review_path,
        &student_cookie,
        Value::Null,
        StatusCode::OK,
    )
    .await;
    assert_eq!(released["final_score"], "5.00");
    assert_eq!(released["show_answers"], true);
    sqlx::query(
        "UPDATE quiz_assignments SET show_score_policy = 'TEACHER_PUBLISH', show_answer_policy = 'NEVER'
         WHERE public_id = ?",
    )
    .bind(&assign_pub).execute(&db).await.unwrap();
    let waiting = assignment_request(
        &app,
        Method::GET,
        &review_path,
        &student_cookie,
        Value::Null,
        StatusCode::OK,
    )
    .await;
    assert!(waiting["final_score"].is_null());

    // 6. Teacher adjusts score with mandatory reason >= 3 chars (EC-QUIZ-005)
    let res = app
        .clone()
        .oneshot(
            Request::builder()
                .method(Method::POST)
                .uri(format!("/api/v1/attempts/{attempt_pub}/adjust-score"))
                .header(header::CONTENT_TYPE, "application/json")
                .header(header::COOKIE, &teacher_cookie)
                .body(Body::from(
                    json!({ "adjusted_score": "4.50", "reason": "Cộng trừ lỗi trình bày" })
                        .to_string(),
                ))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::OK);
    assert_eq!(read_json(res).await["data"]["final_score"], "4.50");
    let published = assignment_request(
        &app,
        Method::GET,
        &review_path,
        &student_cookie,
        Value::Null,
        StatusCode::OK,
    )
    .await;
    assert_eq!(published["final_score"], "4.50");
    assert_eq!(published["show_answers"], false);
    let analytics = assignment_request(
        &app,
        Method::GET,
        &format!("/api/v1/quizzes/{quiz_pub}/analytics"),
        &teacher_cookie,
        Value::Null,
        StatusCode::OK,
    )
    .await;
    assert_eq!(analytics["submitted_attempts"], 1);
    assert_eq!(analytics["question_breakdown"][0]["correct_count"], 1);

    // 7. Teacher reads paginated gradebook (25/page)
    let res = app
        .clone()
        .oneshot(
            Request::builder()
                .uri(format!(
                    "/api/v1/classes/{class_pub}/gradebook?page=1&per_page=25"
                ))
                .header(header::COOKIE, &teacher_cookie)
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::OK);
    let gb = read_json(res).await;
    assert_eq!(gb["meta"]["total"], 1);
    assert_eq!(gb["data"][0]["completed_quizzes"], 1);
}

#[tokio::test]
async fn wave_b_security_files_range206_comments_and_exam_upload() {
    let Some((app, db)) = setup_app_with_db().await else {
        eprintln!("SKIPPING MySQL integration test (staging DB unavailable)");
        return;
    };

    let suffix = easyconnect_server::shared::new_public_id().to_ascii_lowercase();
    let teacher_user = format!("wb_t_{}", &suffix[..8]);
    let student_user = format!("wb_s_{}", &suffix[..8]);

    // Register teacher & capture one-time recovery code
    let res = app
        .clone()
        .oneshot(
            Request::builder()
                .method(Method::POST)
                .uri("/api/v1/auth/register")
                .header(header::CONTENT_TYPE, "application/json")
                .body(Body::from(
                    json!({
                        "name": "WaveB Teacher",
                        "username": teacher_user,
                        "email": format!("{teacher_user}@test.local"),
                        "password": "Password123!",
                        "role": "TEACHER"
                    })
                    .to_string(),
                ))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::OK);
    let t_cookie = res
        .headers()
        .get(header::SET_COOKIE)
        .unwrap()
        .to_str()
        .unwrap()
        .split(';')
        .next()
        .unwrap()
        .to_string();
    let t_reg = read_json(res).await;
    let rec_code = t_reg["data"]["recovery_code"].as_str().unwrap().to_string();

    // Register student
    let res = app
        .clone()
        .oneshot(
            Request::builder()
                .method(Method::POST)
                .uri("/api/v1/auth/register")
                .header(header::CONTENT_TYPE, "application/json")
                .body(Body::from(
                    json!({
                        "name": "WaveB Student",
                        "username": student_user,
                        "email": format!("{student_user}@test.local"),
                        "password": "Password123!",
                        "role": "STUDENT"
                    })
                    .to_string(),
                ))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::OK);
    let s_cookie = res
        .headers()
        .get(header::SET_COOKIE)
        .unwrap()
        .to_str()
        .unwrap()
        .split(';')
        .next()
        .unwrap()
        .to_string();
    let s_pub = read_json(res).await["data"]["user"]["public_id"]
        .as_str()
        .unwrap()
        .to_string();

    // Update profile name + inspect security state
    let res = app
        .clone()
        .oneshot(
            Request::builder()
                .method(Method::PATCH)
                .uri("/api/v1/me/name")
                .header(header::CONTENT_TYPE, "application/json")
                .header(header::COOKIE, &t_cookie)
                .body(Body::from(
                    json!({ "name": "WaveB Teacher Updated" }).to_string(),
                ))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::OK);

    let res = app
        .clone()
        .oneshot(
            Request::builder()
                .uri("/api/v1/account/security")
                .header(header::COOKIE, &t_cookie)
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::OK);
    assert_eq!(read_json(res).await["data"]["has_recovery_code"], true);

    // Offline recovery code flow resets password and rotates recovery code
    let res = app
        .clone()
        .oneshot(
            Request::builder()
                .method(Method::POST)
                .uri("/api/v1/auth/recover-account")
                .header(header::CONTENT_TYPE, "application/json")
                .body(Body::from(
                    json!({
                        "identifier": teacher_user,
                        "recovery_code": rec_code,
                        "new_password": "RecoveredPass99!"
                    })
                    .to_string(),
                ))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::OK);
    assert_eq!(read_json(res).await["data"]["recovered"], true);

    // Re-login with new password
    let res = app
        .clone()
        .oneshot(
            Request::builder()
                .method(Method::POST)
                .uri("/api/v1/auth/login")
                .header(header::CONTENT_TYPE, "application/json")
                .body(Body::from(
                    json!({ "identifier": teacher_user, "password": "RecoveredPass99!" })
                        .to_string(),
                ))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::OK);
    let t_cookie = res
        .headers()
        .get(header::SET_COOKIE)
        .unwrap()
        .to_str()
        .unwrap()
        .split(';')
        .next()
        .unwrap()
        .to_string();

    // Create class, regenerate invite token, test public invite endpoint & student comment
    let res = app
        .clone()
        .oneshot(
            Request::builder()
                .method(Method::POST)
                .uri("/api/v1/classes")
                .header(header::CONTENT_TYPE, "application/json")
                .header(header::COOKIE, &t_cookie)
                .body(Body::from(
                    json!({ "name": "Lớp Toán WaveB", "join_policy": "AUTO_APPROVE" }).to_string(),
                ))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::OK);
    let cls_json = read_json(res).await;
    let cls_pub = cls_json["data"]["public_id"].as_str().unwrap().to_string();
    let cls_code = cls_json["data"]["class_code"].as_str().unwrap().to_string();

    // Regenerate invite & verify public lookup
    let res = app
        .clone()
        .oneshot(
            Request::builder()
                .method(Method::POST)
                .uri(format!("/api/v1/classes/{cls_pub}/invite/regenerate"))
                .header(header::CONTENT_TYPE, "application/json")
                .header(header::COOKIE, &t_cookie)
                .body(Body::from(json!({ "approval_mode": "AUTO" }).to_string()))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::OK);
    let inv_token = read_json(res).await["data"]["token"]
        .as_str()
        .unwrap()
        .to_string();

    let res = app
        .clone()
        .oneshot(
            Request::builder()
                .uri(format!("/api/public/classes/{inv_token}"))
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::OK);

    // Student joins class by code
    let res = app
        .clone()
        .oneshot(
            Request::builder()
                .method(Method::POST)
                .uri("/api/v1/classes/join")
                .header(header::CONTENT_TYPE, "application/json")
                .header(header::COOKIE, &s_cookie)
                .body(Body::from(json!({ "class_code": cls_code }).to_string()))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::OK);

    // Teacher creates student comment & verifies student can read own comment
    let res = app
        .clone()
        .oneshot(
            Request::builder()
                .method(Method::POST)
                .uri(format!("/api/v1/classes/{cls_pub}/comments"))
                .header(header::CONTENT_TYPE, "application/json")
                .header(header::COOKIE, &t_cookie)
                .body(Body::from(
                    json!({
                        "student_public_id": s_pub,
                        "period_type": "MONTHLY",
                        "period_key": "2026-11",
                        "comment": "Tiến bộ rất tốt trong tháng 11."
                    })
                    .to_string(),
                ))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::OK);

    let res = app
        .clone()
        .oneshot(
            Request::builder()
                .uri(format!("/api/v1/classes/{cls_pub}/comments"))
                .header(header::COOKIE, &s_cookie)
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::OK);
    assert_eq!(read_json(res).await["data"].as_array().unwrap().len(), 1);

    // Teacher uploads PDF file via multipart & downloads partial 206 Range
    let boundary = "----ecwavebboundary123";
    let mut mp_body = Vec::new();
    mp_body.extend_from_slice(
        format!(
            "--{boundary}\r\nContent-Disposition: form-data; name=\"file\"; filename=\"lecture.pdf\"\r\nContent-Type: application/pdf\r\n\r\n"
        )
        .as_bytes(),
    );
    mp_body.extend_from_slice(b"%PDF-1.7\n1 0 obj << /Type /Catalog >> endobj\n%%EOF\n");
    mp_body.extend_from_slice(format!("\r\n--{boundary}--\r\n").as_bytes());

    let res = app
        .clone()
        .oneshot(
            Request::builder()
                .method(Method::POST)
                .uri("/api/v1/files/upload")
                .header(
                    header::CONTENT_TYPE,
                    format!("multipart/form-data; boundary={boundary}"),
                )
                .header(header::COOKIE, &t_cookie)
                .body(Body::from(mp_body))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::OK);
    let file_pub = read_json(res).await["data"]["public_id"]
        .as_str()
        .unwrap()
        .to_string();

    let res = app
        .clone()
        .oneshot(
            Request::builder()
                .uri(format!("/api/v1/files/{file_pub}/download"))
                .header(header::RANGE, "bytes=0-7")
                .header(header::COOKIE, &t_cookie)
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::PARTIAL_CONTENT);
    let partial_bytes = res.into_body().collect().await.unwrap().to_bytes();
    assert_eq!(&partial_bytes[..], b"%PDF-1.7");

    // Archiving releases quota. Exercise the same class on a capped and an unlimited plan.
    let archive = format!("/api/v1/classes/{cls_pub}/archive");
    let unarchive = format!("/api/v1/classes/{cls_pub}/unarchive");
    assignment_request(
        &app,
        Method::POST,
        &archive,
        &t_cookie,
        Value::Null,
        StatusCode::OK,
    )
    .await;
    let summary = assignment_request(
        &app,
        Method::GET,
        "/api/v1/subscription",
        &t_cookie,
        Value::Null,
        StatusCode::OK,
    )
    .await;
    assert_eq!(summary["active_classes_count"], 0);
    for name in ["First active class", "Second active class"] {
        assignment_request(
            &app,
            Method::POST,
            "/api/v1/classes",
            &t_cookie,
            json!({"name": name}),
            StatusCode::OK,
        )
        .await;
    }
    let teacher_id: u64 = sqlx::query_scalar("SELECT id FROM users WHERE public_id = ?")
        .bind(t_reg["data"]["user"]["public_id"].as_str().unwrap())
        .fetch_one(&db)
        .await
        .unwrap();
    let package_id = sqlx::query(
        "INSERT INTO easyconnect_packages (code, name, price_year, max_active_classes, is_active, sort_order, created_at, updated_at)
         VALUES (?, 'Quota integration fixture', 0, 2, 0, 0, NOW(), NOW())",
    )
    .bind(format!("TEST_{}", &suffix[10..22]))
    .execute(&db)
    .await
    .unwrap()
    .last_insert_id();
    sqlx::query(
        "INSERT INTO easyconnect_subscriptions (user_id, package_id, status, starts_at, expires_at, created_at, updated_at)
         VALUES (?, ?, 'ACTIVE', NOW(), NOW() + INTERVAL 1 DAY, NOW(), NOW())",
    )
    .bind(teacher_id)
    .bind(package_id)
    .execute(&db)
    .await
    .unwrap();
    let activate = || {
        app.clone().oneshot(
            Request::builder()
                .method(Method::POST)
                .uri(&unarchive)
                .header(header::COOKIE, &t_cookie)
                .body(Body::empty())
                .unwrap(),
        )
    };
    let capped = activate().await.unwrap();
    sqlx::query("UPDATE easyconnect_packages SET max_active_classes = NULL WHERE id = ?")
        .bind(package_id)
        .execute(&db)
        .await
        .unwrap();
    let unlimited = activate().await.unwrap();
    let retry = activate().await.unwrap();
    sqlx::query("DELETE FROM easyconnect_subscriptions WHERE package_id = ?")
        .bind(package_id)
        .execute(&db)
        .await
        .unwrap();
    sqlx::query("DELETE FROM easyconnect_packages WHERE id = ?")
        .bind(package_id)
        .execute(&db)
        .await
        .unwrap();
    assert_eq!(capped.status(), StatusCode::FORBIDDEN);
    assert_eq!(unlimited.status(), StatusCode::OK);
    assert_eq!(retry.status(), StatusCode::OK);
    let summary = assignment_request(
        &app,
        Method::GET,
        "/api/v1/subscription",
        &t_cookie,
        Value::Null,
        StatusCode::OK,
    )
    .await;
    assert_eq!(summary["active_classes_count"], 3);

    // Unified dashboard & learning results
    let res = app
        .clone()
        .oneshot(
            Request::builder()
                .uri("/api/v1/dashboard")
                .header(header::COOKIE, &s_cookie)
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::OK);
    assert_eq!(read_json(res).await["data"]["standalone"], true);
}

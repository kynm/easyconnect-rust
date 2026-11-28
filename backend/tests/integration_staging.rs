#![allow(clippy::unwrap_used, clippy::expect_used)]

use axum::body::Body;
use axum::http::{Method, Request, StatusCode, header};
use base64::{Engine, engine::general_purpose::URL_SAFE_NO_PAD};
use easyconnect_server::app::{AppState, build_router};
use easyconnect_server::config::AppConfig;
use easyconnect_server::database;
use easyconnect_server::shared::{AppMetrics, new_public_id};
use http_body_util::BodyExt;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::sync::Arc;
use tower::ServiceExt;

async fn setup_app() -> Option<axum::Router> {
    setup_app_with_db().await.map(|(app, _)| app)
}

async fn setup_app_with_db() -> Option<(axum::Router, sqlx::MySqlPool)> {
    let _ = tracing_subscriber::fmt().with_test_writer().try_init();
    let db_url = std::env::var("DATABASE_URL")
        .unwrap_or_else(|_| "mysql://root:@127.0.0.1:3306/easyconnect_rust_staging".to_string());
    let mut config = AppConfig::for_testing(db_url);
    config.token_encryption_key =
        Some(base64::engine::general_purpose::STANDARD.encode([53_u8; 32]));
    let config = Arc::new(config);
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

async fn csrf_header(app: &axum::Router, cookie: &str) -> String {
    let response = app
        .clone()
        .oneshot(
            Request::builder()
                .uri("/api/v1/auth/session")
                .header(header::COOKIE, cookie)
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    response
        .headers()
        .get("x-csrf-token")
        .and_then(|value| value.to_str().ok())
        .unwrap_or_default()
        .to_owned()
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
                .header("x-csrf-token", csrf_header(app, cookie).await)
                .header(header::CONTENT_TYPE, "application/json")
                .body(Body::from(payload.to_string()))
                .unwrap(),
        )
        .await
        .unwrap();
    let diagnostic =
        if path.starts_with("/api/classes/") || path.starts_with("/api/public/classes/") {
            "/api/classes/{token}/join"
        } else {
            path
        };
    assert_eq!(response.status(), expected, "{diagnostic}");
    read_json(response).await["data"].clone()
}

async fn submit_test_file(
    app: &axum::Router,
    publication: &str,
    cookie: &str,
    request_key: &str,
) -> axum::response::Response {
    let boundary = "easyconnect-qa-file";
    let body = format!(
        "--{boundary}\r\nContent-Disposition: form-data; name=\"request_key\"\r\n\r\n{request_key}\r\n--{boundary}\r\nContent-Disposition: form-data; name=\"file\"; filename=\"bai-lam.pdf\"\r\nContent-Type: application/pdf\r\n\r\n%PDF-1.4\nBai kiem tra\n%%EOF\r\n--{boundary}--\r\n"
    );
    app.clone()
        .oneshot(
            Request::builder()
                .method(Method::POST)
                .uri(format!(
                    "/api/v1/assignments/{publication}/submissions/upload"
                ))
                .header(header::COOKIE, cookie)
                .header("x-csrf-token", csrf_header(app, cookie).await)
                .header(
                    header::CONTENT_TYPE,
                    format!("multipart/form-data; boundary={boundary}"),
                )
                .body(Body::from(body))
                .unwrap(),
        )
        .await
        .unwrap()
}

#[tokio::test]
async fn class_teaching_staff_respects_workspace_primary_role_and_transfer() {
    let Some(app) = setup_app().await else {
        eprintln!("SKIPPING MySQL integration test (staging DB unavailable)");
        return;
    };
    async fn register(app: &axum::Router, role: &str) -> (String, String, Value) {
        let public = new_public_id().to_ascii_lowercase();
        let username = format!("staff_{}", &public[10..]);
        let email = format!("{username}@example.test");
        let response = app
            .clone()
            .oneshot(
                Request::builder()
                    .method(Method::POST)
                    .uri("/api/v1/auth/register")
                    .header(header::CONTENT_TYPE, "application/json")
                    .body(Body::from(
                        json!({"name":"QA class staffing","username":username,"email":email,
                "password":"QA_class_staff!123","role":role})
                        .to_string(),
                    ))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::OK);
        let cookie = response.headers()[header::SET_COOKIE]
            .to_str()
            .unwrap()
            .split(';')
            .next()
            .unwrap()
            .to_owned();
        (
            cookie,
            email,
            read_json(response).await["data"]["user"].clone(),
        )
    }
    let (primary, _, owner) = register(&app, "TEACHER").await;
    let (colleague, email, teacher) = register(&app, "TEACHER").await;
    let (student, student_email, _) = register(&app, "STUDENT").await;
    let created = assignment_request(
        &app,
        Method::POST,
        "/api/v1/classes",
        &primary,
        json!({"name":"Lớp kiểm tra nhân sự"}),
        StatusCode::OK,
    )
    .await;
    let class = format!("/api/v1/classes/{}", created["public_id"].as_str().unwrap());
    let cover = format!("{class}/cover");
    let invalid_image = "--coverqa\r\nContent-Disposition: form-data; name=\"file\"; filename=\"cover.png\"\r\nContent-Type: image/png\r\n\r\n<html>bad image</html>\r\n--coverqa--\r\n";
    let invalid_cover = app
        .clone()
        .oneshot(
            Request::builder()
                .method(Method::POST)
                .uri(&cover)
                .header(header::COOKIE, &primary)
                .header("x-csrf-token", csrf_header(&app, &primary).await)
                .header(
                    header::CONTENT_TYPE,
                    "multipart/form-data; boundary=coverqa",
                )
                .body(Body::from(invalid_image))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(invalid_cover.status(), StatusCode::UNPROCESSABLE_ENTITY);
    assignment_request(
        &app,
        Method::DELETE,
        &cover,
        &student,
        Value::Null,
        StatusCode::FORBIDDEN,
    )
    .await;
    let staff = format!("{class}/teaching-staff");
    let teacher_path = format!("{staff}/{}", teacher["public_id"].as_str().unwrap());
    let invite = json!({"email":email, "role":"ASSISTANT"});
    assignment_request(
        &app,
        Method::POST,
        &staff,
        &colleague,
        invite.clone(),
        StatusCode::FORBIDDEN,
    )
    .await;
    assignment_request(
        &app,
        Method::POST,
        &staff,
        &student,
        invite.clone(),
        StatusCode::FORBIDDEN,
    )
    .await;
    assignment_request(
        &app,
        Method::POST,
        &staff,
        &primary,
        json!({"email":student_email,"role":"TEACHER"}),
        StatusCode::NOT_FOUND,
    )
    .await;
    assignment_request(
        &app,
        Method::POST,
        &staff,
        &primary,
        invite.clone(),
        StatusCode::OK,
    )
    .await;
    assignment_request(
        &app,
        Method::GET,
        &class,
        &colleague,
        Value::Null,
        StatusCode::NOT_FOUND,
    )
    .await;
    let switch = format!(
        "/api/v1/workspaces/{}/switch",
        owner["active_workspace_public_id"].as_str().unwrap()
    );
    assignment_request(
        &app,
        Method::POST,
        &switch,
        &colleague,
        Value::Null,
        StatusCode::OK,
    )
    .await;
    let shared = assignment_request(
        &app,
        Method::GET,
        &class,
        &colleague,
        Value::Null,
        StatusCode::OK,
    )
    .await;
    assert_eq!(shared["member_role"], "ASSISTANT");
    assignment_request(
        &app,
        Method::PATCH,
        &teacher_path,
        &primary,
        json!({"role":"TEACHER"}),
        StatusCode::OK,
    )
    .await;
    assignment_request(
        &app,
        Method::DELETE,
        &teacher_path,
        &primary,
        Value::Null,
        StatusCode::OK,
    )
    .await;
    assignment_request(
        &app,
        Method::GET,
        &class,
        &colleague,
        Value::Null,
        StatusCode::NOT_FOUND,
    )
    .await;
    assignment_request(&app, Method::POST, &staff, &primary, invite, StatusCode::OK).await;
    let transfer = format!("{teacher_path}/primary");
    assignment_request(
        &app,
        Method::POST,
        &transfer,
        &colleague,
        Value::Null,
        StatusCode::NOT_FOUND,
    )
    .await;
    assignment_request(
        &app,
        Method::POST,
        &transfer,
        &primary,
        Value::Null,
        StatusCode::OK,
    )
    .await;
    let promoted = assignment_request(
        &app,
        Method::GET,
        &class,
        &colleague,
        Value::Null,
        StatusCode::OK,
    )
    .await;
    let former_primary = assignment_request(
        &app,
        Method::GET,
        &class,
        &primary,
        Value::Null,
        StatusCode::OK,
    )
    .await;
    assert_eq!(promoted["member_role"], "OWNER");
    assert_eq!(former_primary["member_role"], "TEACHER");
}

async fn check_class_feed(app: &axum::Router, class: &str, teacher: &str, student: &str) {
    let feed = format!("/api/v1/classes/{class}/feed");
    let settings = format!("{feed}/settings");
    assignment_request(
        app,
        Method::PATCH,
        &settings,
        student,
        json!({"allow_student_posts":true}),
        StatusCode::FORBIDDEN,
    )
    .await;
    assignment_request(
        app,
        Method::PATCH,
        &settings,
        teacher,
        json!({"allow_student_posts":true}),
        StatusCode::OK,
    )
    .await;
    let post = assignment_request(
        app,
        Method::POST,
        &feed,
        student,
        json!({"content":"Bài thử của học sinh"}),
        StatusCode::OK,
    )
    .await;
    assert_eq!(post["author_type"], "STUDENT");
    assert_eq!(post["can_edit"], true);
    assert_eq!(post["can_pin"], false);
    assert!(post.get("id").is_none());
    let public_id = post["public_id"].as_str().unwrap();
    assert!(easyconnect_server::shared::is_valid_public_id(public_id));
    let path = format!("{feed}/{public_id}");
    assignment_request(
        app,
        Method::PATCH,
        &path,
        teacher,
        json!({"content":"Không được sửa"}),
        StatusCode::FORBIDDEN,
    )
    .await;
    assignment_request(
        app,
        Method::PATCH,
        &path,
        student,
        json!({"content":"Đã sửa", "is_pinned":true}),
        StatusCode::FORBIDDEN,
    )
    .await;
    let edited = assignment_request(
        app,
        Method::PATCH,
        &path,
        student,
        json!({"content":"Đã sửa"}),
        StatusCode::OK,
    )
    .await;
    assert_eq!(edited["content"], "Đã sửa");
    let moderated = assignment_request(
        app,
        Method::PATCH,
        &path,
        teacher,
        json!({"is_pinned":true, "is_hidden":true}),
        StatusCode::OK,
    )
    .await;
    assert_eq!(moderated["is_hidden"], true);
    assert_eq!(moderated["is_pinned"], true);
    let visible = assignment_request(
        app,
        Method::GET,
        &feed,
        student,
        Value::Null,
        StatusCode::OK,
    )
    .await;
    assert_eq!(visible, json!([]));
    let visible = assignment_request(
        app,
        Method::GET,
        &format!("{feed}?per_page=1&page=400"),
        teacher,
        Value::Null,
        StatusCode::OK,
    )
    .await;
    assert_eq!(visible[0]["public_id"], public_id);
    assignment_request(
        app,
        Method::DELETE,
        &path,
        teacher,
        Value::Null,
        StatusCode::OK,
    )
    .await;
    assignment_request(
        app,
        Method::PATCH,
        &path,
        teacher,
        json!({"is_hidden":false}),
        StatusCode::NOT_FOUND,
    )
    .await;
    assignment_request(
        app,
        Method::PATCH,
        &settings,
        teacher,
        json!({"allow_student_posts":false}),
        StatusCode::OK,
    )
    .await;
    assignment_request(
        app,
        Method::POST,
        &feed,
        student,
        json!({"content":"Bài bị chặn"}),
        StatusCode::FORBIDDEN,
    )
    .await;
}

async fn essay_file_request(
    app: &axum::Router,
    path: &str,
    cookie: &str,
    settings: Value,
) -> axum::response::Response {
    let boundary = "essay-qa";
    let data = format!(
        "--{boundary}\r\nContent-Disposition: form-data; name=\"data\"\r\n\r\n{settings}\r\n--{boundary}\r\nContent-Disposition: form-data; name=\"file\"; filename=\"de-bai.pdf\"\r\nContent-Type: application/pdf\r\n\r\n%PDF-1.4\nDe bai kiem tra\n%%EOF\r\n--{boundary}--\r\n"
    );
    app.clone()
        .oneshot(
            Request::builder()
                .method(Method::POST)
                .uri(path)
                .header(header::COOKIE, cookie)
                .header("x-csrf-token", csrf_header(app, cookie).await)
                .header(
                    header::CONTENT_TYPE,
                    format!("multipart/form-data; boundary={boundary}"),
                )
                .body(Body::from(data))
                .unwrap(),
        )
        .await
        .unwrap()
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
    let Some((app, db)) = setup_app_with_db().await else {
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
                .header("x-csrf-token", csrf_header(&app, &teacher_cookie).await)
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
                .header("x-csrf-token", csrf_header(&app, &student_cookie).await)
                .body(Body::from(json!({ "class_code": class_code }).to_string()))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::OK);
    let join_body = read_json(res).await;
    assert_eq!(join_body["data"]["membership_status"], "PENDING");
    assignment_request(
        &app,
        Method::GET,
        &format!("/api/v1/classes/{class_pub}/feed"),
        &student_cookie,
        Value::Null,
        StatusCode::FORBIDDEN,
    )
    .await;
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
                .header("x-csrf-token", csrf_header(&app, &student_cookie).await)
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
                .header("x-csrf-token", csrf_header(&app, &teacher_cookie).await)
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::OK);
    let roster = read_json(res).await;
    assert_eq!(roster["data"].as_array().unwrap().len(), 2);

    check_class_feed(&app, &class_pub, &teacher_cookie, &student_cookie).await;
    let lesson = assignment_request(
        &app,
        Method::POST,
        "/api/v1/lessons",
        &teacher_cookie,
        json!({"title":"Bài giảng thử nghiệm"}),
        StatusCode::OK,
    )
    .await;
    let lesson_id = lesson["public_id"].as_str().unwrap();
    let lesson_path = format!("/api/v1/classes/{class_pub}/lessons/{lesson_id}/publish");
    assignment_request(
        &app,
        Method::POST,
        &lesson_path,
        &teacher_cookie,
        Value::Null,
        StatusCode::OK,
    )
    .await;
    assignment_request(
        &app,
        Method::DELETE,
        &lesson_path,
        &student_cookie,
        Value::Null,
        StatusCode::FORBIDDEN,
    )
    .await;
    let materials_path = format!("/api/v1/classes/{class_pub}/materials");
    let materials = assignment_request(
        &app,
        Method::GET,
        &materials_path,
        &student_cookie,
        Value::Null,
        StatusCode::OK,
    )
    .await;
    assert_eq!(materials["lessons"][0]["public_id"], lesson_id);
    assignment_request(
        &app,
        Method::DELETE,
        &lesson_path,
        &teacher_cookie,
        Value::Null,
        StatusCode::OK,
    )
    .await;
    let materials = assignment_request(
        &app,
        Method::GET,
        &materials_path,
        &student_cookie,
        Value::Null,
        StatusCode::OK,
    )
    .await;
    assert_eq!(materials["lessons"], json!([]));
    let library = assignment_request(
        &app,
        Method::GET,
        "/api/v1/lessons",
        &teacher_cookie,
        Value::Null,
        StatusCode::OK,
    )
    .await;
    assert!(
        library
            .as_array()
            .unwrap()
            .iter()
            .any(|entry| entry["public_id"] == lesson_id)
    );
    let create_lesson = format!("/api/v1/classes/{class_pub}/lessons");
    let mut lesson_fields = json!({
        "title":"Bài giảng Markdown","teaching_date":"2026-11-27","content":"**Bài mẫu**",
        "video_url":"https://www.youtube.com/watch?v=dQw4w9WgXcQ","status":"PUBLISHED"
    });
    let public_id = assignment_request(
        &app,
        Method::POST,
        &create_lesson,
        &teacher_cookie,
        lesson_fields.clone(),
        StatusCode::OK,
    )
    .await;
    let details = format!("{create_lesson}/{}", public_id.as_str().unwrap());
    let historical_blocks = json!([
        {"type":"content","content":"**Bài mẫu**"},
        {"type":"attachment","path":format!("lessons/{}/original.pdf", body["data"]["user"]["public_id"].as_str().unwrap()),"name":"original.pdf","mime":"application/pdf"}
    ]);
    sqlx::query("UPDATE lessons SET blocks = ? WHERE public_id = ?")
        .bind(sqlx::types::Json(historical_blocks))
        .bind(public_id.as_str().unwrap())
        .execute(&db)
        .await
        .unwrap();
    let lesson = assignment_request(
        &app,
        Method::GET,
        &details,
        &student_cookie,
        Value::Null,
        StatusCode::OK,
    )
    .await;
    assert_eq!(lesson["content"], "**Bài mẫu**");
    assert!(lesson.get("id").is_none());
    assert_eq!(lesson["can_edit"], false);
    assert_eq!(lesson["attachments"][0]["name"], "original.pdf");
    assert!(lesson["attachments"][0]["legacy_key"].is_null());
    let edit_details = assignment_request(
        &app,
        Method::GET,
        &details,
        &teacher_cookie,
        Value::Null,
        StatusCode::OK,
    )
    .await;
    lesson_fields["remove_legacy_keys"] = json!([edit_details["attachments"][0]["legacy_key"]
        .as_str()
        .unwrap()]);
    lesson_fields["status"] = json!("DRAFT");
    assignment_request(
        &app,
        Method::PATCH,
        &details,
        &student_cookie,
        lesson_fields.clone(),
        StatusCode::FORBIDDEN,
    )
    .await;
    assignment_request(
        &app,
        Method::PATCH,
        &details,
        &teacher_cookie,
        lesson_fields,
        StatusCode::OK,
    )
    .await;
    let saved_lesson = assignment_request(
        &app,
        Method::GET,
        &details,
        &teacher_cookie,
        Value::Null,
        StatusCode::OK,
    )
    .await;
    assert_eq!(saved_lesson["attachments"], json!([]));
    assignment_request(
        &app,
        Method::GET,
        &details,
        &student_cookie,
        Value::Null,
        StatusCode::NOT_FOUND,
    )
    .await;
    let materials = assignment_request(
        &app,
        Method::GET,
        &materials_path,
        &student_cookie,
        Value::Null,
        StatusCode::OK,
    )
    .await;
    assert_eq!(materials["lessons"], json!([]));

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
    let draft_path = format!("/api/v1/assignments/{assignment_id}");
    let edited =
        json!({"title":"Bài tập đã sửa", "description":"Mô tả đã sửa", "max_score":"10.00"});
    assignment_request(
        &app,
        Method::PATCH,
        &draft_path,
        &student_cookie,
        edited.clone(),
        StatusCode::FORBIDDEN,
    )
    .await;
    assignment_request(
        &app,
        Method::PATCH,
        &draft_path,
        &teacher_cookie,
        edited.clone(),
        StatusCode::OK,
    )
    .await;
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
    let class_assignments = format!("/api/v1/classes/{class_pub}/assignments");
    let rows = assignment_request(
        &app,
        Method::GET,
        &class_assignments,
        &teacher_cookie,
        Value::Null,
        StatusCode::OK,
    )
    .await;
    assert_eq!(rows[0]["public_id"], publication_id);
    assert_eq!(rows[0]["target_count"], 1);
    assert_eq!(rows[0]["submitted_count"], 0);
    assert_eq!(rows[0]["assigned_student_ids"], json!([assigned_student]));
    let update_path = format!("{class_assignments}/{publication_id}");
    let publication_update = json!({
        "title": "Bài tập đã sửa", "description": "Mô tả đã sửa", "max_score": "10",
        "submission_type": "TEXT", "allow_late": true, "allow_resubmit": false,
        "assignment_scope": "selected", "student_public_ids": [assigned_student]
    });
    assignment_request(
        &app,
        Method::PATCH,
        &update_path,
        &student_cookie,
        publication_update.clone(),
        StatusCode::FORBIDDEN,
    )
    .await;
    assignment_request(
        &app,
        Method::PATCH,
        &update_path,
        &teacher_cookie,
        publication_update,
        StatusCode::OK,
    )
    .await;
    assignment_request(
        &app,
        Method::GET,
        &class_assignments,
        &student_cookie,
        Value::Null,
        StatusCode::FORBIDDEN,
    )
    .await;
    let rows = assignment_request(
        &app,
        Method::GET,
        &format!("/api/v1/learning/assignments?class_public_id={class_pub}"),
        &student_cookie,
        Value::Null,
        StatusCode::OK,
    )
    .await;
    assert_eq!(rows[0]["public_id"], publication_id);
    assignment_request(
        &app,
        Method::PATCH,
        &draft_path,
        &teacher_cookie,
        edited,
        StatusCode::CONFLICT,
    )
    .await;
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
            .any(|row| row["public_id"] == publication_id && row["title"] == "Bài tập đã sửa")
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

    let class_gradebook = format!("/api/v1/classes/{class_pub}/gradebook/details");
    let gradebook = assignment_request(
        &app,
        Method::GET,
        &class_gradebook,
        &teacher_cookie,
        Value::Null,
        StatusCode::OK,
    )
    .await;
    assert_eq!(gradebook["headers"][0]["public_id"], publication_id);
    assert_eq!(gradebook["rows"][0]["cells"][0]["score"], "8.50");
    assert_eq!(
        gradebook["rows"][0]["overall_average"]
            .as_str()
            .unwrap()
            .parse::<f64>()
            .unwrap(),
        8.5
    );
    assignment_request(
        &app,
        Method::GET,
        &class_gradebook,
        &student_cookie,
        Value::Null,
        StatusCode::FORBIDDEN,
    )
    .await;

    let file_homework = assignment_request(
        &app,
        Method::POST,
        "/api/v1/assignments",
        &teacher_cookie,
        json!({"title":"Bài tập nộp PDF", "submission_type":"FILE_UPLOAD"}),
        StatusCode::OK,
    )
    .await;
    let file_assignment = file_homework["public_id"].as_str().unwrap();
    let file_delivery = assignment_request(
        &app,
        Method::POST,
        &format!("/api/v1/assignments/{file_assignment}/publications"),
        &teacher_cookie,
        json!({"class_public_id":class_pub,"allow_late":false,"allow_resubmit":true}),
        StatusCode::OK,
    )
    .await;
    let file_publication = file_delivery["public_id"].as_str().unwrap();
    let request_key = uuid::Uuid::new_v4().to_string();
    let uploaded = submit_test_file(&app, file_publication, &student_cookie, &request_key).await;
    assert_eq!(uploaded.status(), StatusCode::OK);
    let submitted_file = read_json(uploaded).await;
    let file_id = submitted_file["data"]["files"][0]["public_id"]
        .as_str()
        .unwrap();
    let repeated = submit_test_file(&app, file_publication, &student_cookie, &request_key).await;
    assert_eq!(repeated.status(), StatusCode::OK);
    assert_eq!(
        read_json(repeated).await["data"]["files"][0]["public_id"],
        file_id
    );
    let download = app
        .clone()
        .oneshot(
            Request::builder()
                .uri(format!("/api/v1/submission-files/{file_id}/download"))
                .header(header::COOKIE, &teacher_cookie)
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(download.status(), StatusCode::OK);
    assert!(
        download.headers()[header::CONTENT_DISPOSITION]
            .to_str()
            .unwrap()
            .starts_with("attachment")
    );
    sqlx::query(
        "UPDATE assignment_publications SET due_at = NOW() - INTERVAL 1 MINUTE WHERE public_id = ?",
    )
    .bind(file_publication)
    .execute(&db)
    .await
    .unwrap();
    assert_eq!(
        submit_test_file(
            &app,
            file_publication,
            &student_cookie,
            &uuid::Uuid::new_v4().to_string()
        )
        .await
        .status(),
        StatusCode::FORBIDDEN
    );

    let now = chrono::Utc::now();
    let essay = essay_file_request(
        &app,
        "/api/v1/essay-assessments",
        &teacher_cookie,
        json!({
            "class_public_id":class_pub, "title":"Kiểm tra tự luận",
            "max_score":"10.00","open_at": now - chrono::Duration::minutes(1),
            "due_at":now + chrono::Duration::minutes(30),"allow_late":false,"allow_resubmit":true
        }),
    )
    .await;
    assert_eq!(essay.status(), StatusCode::OK);
    let essay_body = read_json(essay).await;
    let essay_pub = essay_body["data"]["public_id"].as_str().unwrap();
    let essay_key = uuid::Uuid::new_v4().to_string();
    assert_eq!(
        submit_test_file(&app, essay_pub, &student_cookie, &essay_key)
            .await
            .status(),
        StatusCode::FORBIDDEN
    );
    let transition = format!("/api/v1/essay-assessments/{essay_pub}/status");
    assignment_request(
        &app,
        Method::POST,
        &transition,
        &teacher_cookie,
        json!({"status":"PUBLISHED"}),
        StatusCode::OK,
    )
    .await;
    let uploaded = submit_test_file(&app, essay_pub, &student_cookie, &essay_key).await;
    assert_eq!(uploaded.status(), StatusCode::OK);
    let essays = assignment_request(
        &app,
        Method::GET,
        &format!("/api/v1/essay-assessments?class_public_id={class_pub}"),
        &teacher_cookie,
        Value::Null,
        StatusCode::OK,
    )
    .await;
    assert_eq!(essays[0]["essay"]["public_id"], essay_pub);
    let student_essay = read_json(uploaded).await;
    let essay_sub = student_essay["data"]["public_id"].as_str().unwrap();
    let save_grade = format!("/api/v1/essay-submissions/{essay_sub}/draft-grade");
    let draft = essay_file_request(
        &app,
        &save_grade,
        &teacher_cookie,
        json!({"score":"7.50","feedback":"Nhận xét thử","expected_version":1}),
    )
    .await;
    assert_eq!(draft.status(), StatusCode::OK);
    let list = assignment_request(
        &app,
        Method::GET,
        "/api/v1/learning/assignments",
        &student_cookie,
        Value::Null,
        StatusCode::OK,
    )
    .await;
    let initial = list
        .as_array()
        .unwrap()
        .iter()
        .find(|row| row["public_id"] == essay_pub)
        .unwrap();
    assert!(initial["score"].is_null());
    assert!(initial["feedback_files"].as_array().unwrap().is_empty());
    let publish = format!("/api/v1/essay-submissions/{essay_sub}/publish-grade");
    assignment_request(
        &app,
        Method::POST,
        &publish,
        &teacher_cookie,
        Value::Null,
        StatusCode::OK,
    )
    .await;
    let list = assignment_request(
        &app,
        Method::GET,
        "/api/v1/learning/assignments",
        &student_cookie,
        Value::Null,
        StatusCode::OK,
    )
    .await;
    let released = list
        .as_array()
        .unwrap()
        .iter()
        .find(|row| row["public_id"] == essay_pub)
        .unwrap();
    assert_eq!(released["score"], "7.50");
    assert_eq!(released["feedback_files"][0]["name"], "de-bai.pdf");
    assignment_request(
        &app,
        Method::POST,
        &transition,
        &teacher_cookie,
        json!({"status":"CLOSED"}),
        StatusCode::OK,
    )
    .await;

    let package: String = sqlx::query_scalar(
        "SELECT code FROM easyconnect_packages WHERE is_active = 1 AND price_year > 0 ORDER BY price_year LIMIT 1",
    )
    .fetch_one(&db).await.unwrap();
    let configure_order = json!({"package_code":package});
    let order = assignment_request(
        &app,
        Method::POST,
        "/api/v1/orders",
        &teacher_cookie,
        configure_order.clone(),
        StatusCode::OK,
    )
    .await;
    let duplicate = assignment_request(
        &app,
        Method::POST,
        "/api/v1/orders",
        &teacher_cookie,
        configure_order.clone(),
        StatusCode::OK,
    )
    .await;
    assert_eq!(order["public_id"], duplicate["public_id"]);
    let order_id = order["public_id"].as_str().unwrap();
    let order_path = format!("/api/v1/orders/{order_id}");
    assignment_request(
        &app,
        Method::GET,
        &order_path,
        &student_cookie,
        Value::Null,
        StatusCode::FORBIDDEN,
    )
    .await;
    let order_detail = assignment_request(
        &app,
        Method::GET,
        &order_path,
        &teacher_cookie,
        Value::Null,
        StatusCode::OK,
    )
    .await;
    assert_eq!(order_detail["order"]["order_type"], "NEW");
    let approve = format!("/api/v1/admin/orders/{order_id}/approve");
    for (role, status) in [
        ("VIEWER", StatusCode::FORBIDDEN),
        ("FINANCE_ADMIN", StatusCode::OK),
    ] {
        sqlx::query("UPDATE users SET default_role = ? WHERE username = ?")
            .bind(role)
            .bind(&student_user)
            .execute(&db)
            .await
            .unwrap();
        assignment_request(
            &app,
            Method::POST,
            &approve,
            &student_cookie,
            Value::Null,
            status,
        )
        .await;
        assignment_request(
            &app,
            Method::POST,
            "/api/v1/admin/notifications",
            &student_cookie,
            json!({"title":"Fixture","body":"Role check"}),
            StatusCode::FORBIDDEN,
        )
        .await;
        assignment_request(
            &app,
            Method::POST,
            "/api/v1/admin/administrators",
            &student_cookie,
            json!({"user_public_id":easyconnect_server::shared::new_public_id(),"role":"ADMIN"}),
            StatusCode::FORBIDDEN,
        )
        .await;
    }
    sqlx::query("UPDATE users SET default_role = 'STUDENT' WHERE username = ?")
        .bind(&student_user)
        .execute(&db)
        .await
        .unwrap();
    let receipt = assignment_request(
        &app,
        Method::GET,
        &order_path,
        &teacher_cookie,
        Value::Null,
        StatusCode::OK,
    )
    .await;
    assert!(receipt["receipt"]["receipt_number"].is_string());
    assert!(receipt["payment"].is_null());
    let renewal = assignment_request(
        &app,
        Method::POST,
        "/api/v1/orders",
        &teacher_cookie,
        configure_order,
        StatusCode::OK,
    )
    .await;
    let renewal_id = renewal["public_id"].as_str().unwrap();
    let renewal_detail = assignment_request(
        &app,
        Method::GET,
        &format!("/api/v1/orders/{renewal_id}"),
        &teacher_cookie,
        Value::Null,
        StatusCode::OK,
    )
    .await;
    assert_eq!(renewal_detail["order"]["order_type"], "RENEW");
    assignment_request(
        &app,
        Method::POST,
        &format!("/api/v1/orders/{renewal_id}/cancel"),
        &teacher_cookie,
        Value::Null,
        StatusCode::OK,
    )
    .await;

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
    assert_eq!(token.len(), 64);
    let stored: String =
        sqlx::query_scalar("SELECT token FROM class_invitations WHERE public_id = ?")
            .bind(invite["public_id"].as_str().unwrap())
            .fetch_one(&db)
            .await
            .unwrap();
    assert!(stored.starts_with("ec_gcm_v1:"));
    let invite_settings = format!("/api/v1/classes/{invited_class_id}/invite");
    let mut settings = json!({
        "public_id":invite["public_id"],"approval_mode":"REQUIRE_APPROVAL","is_active":false,"max_members":500
    });
    assignment_request(
        &app,
        Method::PATCH,
        &invite_settings,
        &student_cookie,
        settings.clone(),
        StatusCode::FORBIDDEN,
    )
    .await;
    let paused = assignment_request(
        &app,
        Method::PATCH,
        &invite_settings,
        &teacher_cookie,
        settings.clone(),
        StatusCode::OK,
    )
    .await;
    assert_eq!(paused["is_active"], 0);
    assert_eq!(paused["token"].as_str(), Some(token));
    let public_invite = format!("/api/public/classes/{token}");
    assignment_request(
        &app,
        Method::GET,
        &public_invite,
        "",
        Value::Null,
        StatusCode::NOT_FOUND,
    )
    .await;
    settings["is_active"] = json!(true);
    let reopened = assignment_request(
        &app,
        Method::PATCH,
        &invite_settings,
        &teacher_cookie,
        settings,
        StatusCode::OK,
    )
    .await;
    assert_eq!(reopened["token"].as_str(), Some(token));
    assignment_request(
        &app,
        Method::GET,
        &public_invite,
        "",
        Value::Null,
        StatusCode::OK,
    )
    .await;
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
                .header("x-csrf-token", csrf_header(&app, &teacher_cookie).await)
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
                .header("x-csrf-token", csrf_header(&app, &teacher_cookie).await)
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::UNAUTHORIZED);

    // A valid reset link is short-lived, single-use and revokes prior sessions.
    let email = format!("{student_user}@example.test");
    sqlx::query("UPDATE users SET email = ?, email_verified_at = NOW() WHERE username = ?")
        .bind(&email)
        .bind(&student_user)
        .execute(&db)
        .await
        .unwrap();
    let raw_token = uuid::Uuid::new_v4().simple().to_string();
    let stored_token = hex::encode(Sha256::digest(raw_token.as_bytes()));
    sqlx::query(
        "INSERT INTO password_reset_tokens (email, token, created_at) VALUES (?, ?, NOW())",
    )
    .bind(&email)
    .bind(stored_token)
    .execute(&db)
    .await
    .unwrap();
    let reset = json!({"email": email, "token": raw_token, "new_password":"PasswordReplaced!2026"});
    let reset_path = "/api/v1/auth/reset-password";
    assignment_request(
        &app,
        Method::POST,
        reset_path,
        "",
        reset.clone(),
        StatusCode::OK,
    )
    .await;
    assignment_request(
        &app,
        Method::GET,
        "/api/v1/me",
        &student_cookie,
        Value::Null,
        StatusCode::UNAUTHORIZED,
    )
    .await;
    assignment_request(
        &app,
        Method::POST,
        reset_path,
        "",
        reset,
        StatusCode::UNPROCESSABLE_ENTITY,
    )
    .await;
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

    let remembered = app
        .clone()
        .oneshot(
            Request::builder()
                .method(Method::POST)
                .uri("/api/v1/auth/login")
                .header(header::CONTENT_TYPE, "application/json")
                .header("x-forwarded-for", "192.0.2.40")
                .body(Body::from(
                    json!({
                        "identifier": teacher_user,
                        "password": "StrongPassword@2026",
                        "remember": true
                    })
                    .to_string(),
                ))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(remembered.status(), StatusCode::OK);
    let set_cookie = remembered.headers()[header::SET_COOKIE].to_str().unwrap();
    assert!(set_cookie.contains("Max-Age=2592000"));
    assert!(set_cookie.contains("HttpOnly"));
    assert!(!set_cookie.contains("Domain="));

    for csrf in ["", "not-the-session-token"] {
        let refused = app
            .clone()
            .oneshot(
                Request::builder()
                    .method(Method::POST)
                    .uri("/api/v1/auth/logout")
                    .header(header::COOKIE, &teacher_cookie)
                    .header("x-csrf-token", csrf)
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(refused.status(), StatusCode::FORBIDDEN);
    }

    let res = app
        .clone()
        .oneshot(
            Request::builder()
                .method(Method::POST)
                .uri("/api/v1/classes")
                .header(header::CONTENT_TYPE, "application/json")
                .header(header::COOKIE, &teacher_cookie)
                .header("x-csrf-token", csrf_header(&app, &teacher_cookie).await)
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
                .header("x-csrf-token", csrf_header(&app, &student_cookie).await)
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
                .header("x-csrf-token", csrf_header(&app, &teacher_cookie).await)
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
                .header("x-csrf-token", csrf_header(&app, &student_cookie).await)
                .body(Body::from(json!({ "class_code": class_code }).to_string()))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::OK);

    let roadmap = format!("/api/v1/classes/{class_pub}/roadmap");
    let schedules = format!("/api/v1/classes/{class_pub}/schedules");
    let monday = json!({"day_of_week":2,"start_time":"08:00","end_time":"09:30","room":"P.01"});
    let schedule = json!({"schedules":[monday.clone()]});
    assignment_request(
        &app,
        Method::PATCH,
        &schedules,
        &student_cookie,
        schedule.clone(),
        StatusCode::FORBIDDEN,
    )
    .await;
    let saved = assignment_request(
        &app,
        Method::PATCH,
        &schedules,
        &teacher_cookie,
        schedule,
        StatusCode::OK,
    )
    .await;
    assert_eq!(saved[0]["start_time"], "08:00");
    assignment_request(
        &app,
        Method::PATCH,
        &schedules,
        &teacher_cookie,
        json!({
            "schedules":[monday,{"day_of_week":2,"start_time":"09:00","end_time":"11:00"}]
        }),
        StatusCode::UNPROCESSABLE_ENTITY,
    )
    .await;
    let student_schedule = assignment_request(
        &app,
        Method::GET,
        &schedules,
        &student_cookie,
        Value::Null,
        StatusCode::OK,
    )
    .await;
    assert_eq!(student_schedule, saved);
    let phase = assignment_request(
        &app,
        Method::POST,
        &roadmap,
        &teacher_cookie,
        json!({"title":"Ôn tập đại số"}),
        StatusCode::OK,
    )
    .await;
    let phase_id = phase["public_id"].as_str().unwrap();
    let create_item = format!("{roadmap}/phases/{phase_id}/sub-items");
    let link_path = format!("{roadmap}/link-options");
    assignment_request(
        &app,
        Method::GET,
        &link_path,
        &teacher_cookie,
        Value::Null,
        StatusCode::OK,
    )
    .await;
    assignment_request(
        &app,
        Method::GET,
        &link_path,
        &student_cookie,
        Value::Null,
        StatusCode::FORBIDDEN,
    )
    .await;
    for link in [
        json!({"kind":"URL", "url":"javascript:alert(1)"}),
        json!({"kind":"QUIZ", "public_id":new_public_id()}),
    ] {
        assignment_request(
            &app,
            Method::POST,
            &create_item,
            &teacher_cookie,
            json!({"title":"Mục học có liên kết","link":link}),
            StatusCode::UNPROCESSABLE_ENTITY,
        )
        .await;
    }
    let phase_path = format!("{roadmap}/{phase_id}");
    let phase_fields = json!({
        "title":"Giai đoạn đã cập nhật", "expected_completion_date":"2027-01-15", "note":"Ôn tập"
    });
    assignment_request(
        &app,
        Method::PATCH,
        &phase_path,
        &student_cookie,
        phase_fields.clone(),
        StatusCode::FORBIDDEN,
    )
    .await;
    let updated = assignment_request(
        &app,
        Method::PATCH,
        &phase_path,
        &teacher_cookie,
        phase_fields,
        StatusCode::OK,
    )
    .await;
    assert_eq!(updated["expected_completion_date"], "2027-01-15");
    assert_eq!(updated["note"], "Ôn tập");
    let completion = format!("{phase_path}/completion");
    let updated = assignment_request(
        &app,
        Method::PATCH,
        &completion,
        &teacher_cookie,
        json!({"is_completed":true}),
        StatusCode::OK,
    )
    .await;
    assert_eq!(updated["is_completed"], true);
    let second = assignment_request(
        &app,
        Method::POST,
        &roadmap,
        &teacher_cookie,
        json!({"title":"Giai đoạn thứ hai"}),
        StatusCode::OK,
    )
    .await;
    let reorder = format!("{roadmap}/reorder");
    assignment_request(
        &app,
        Method::PATCH,
        &reorder,
        &teacher_cookie,
        json!({"items":[{"public_id":phase_id,"sort_order":1}]}),
        StatusCode::UNPROCESSABLE_ENTITY,
    )
    .await;
    let reordered = assignment_request(&app, Method::PATCH, &reorder, &teacher_cookie,
        json!({"items":[{"public_id":second["public_id"],"sort_order":1},{"public_id":phase_id,"sort_order":2}]}),
        StatusCode::OK).await;
    assert_eq!(reordered[0]["public_id"], second["public_id"]);
    let visible = assignment_request(
        &app,
        Method::GET,
        &roadmap,
        &student_cookie,
        Value::Null,
        StatusCode::OK,
    )
    .await;
    assert_eq!(visible[1]["title"], "Giai đoạn đã cập nhật");
    assert_eq!(visible[1]["is_completed"], true);
    let item = assignment_request(
        &app,
        Method::POST,
        &create_item,
        &teacher_cookie,
        json!({"title":"Giải bài mẫu", "student_public_ids":null}),
        StatusCode::OK,
    )
    .await;
    let unassigned_item = assignment_request(
        &app,
        Method::POST,
        &create_item,
        &teacher_cookie,
        json!({"title":"Mục chưa giao", "student_public_ids":[]}),
        StatusCode::OK,
    )
    .await;
    let item_id = item["public_id"].as_str().unwrap();
    let items = format!("{roadmap}/sub-items");
    let student_items = assignment_request(
        &app,
        Method::GET,
        &items,
        &student_cookie,
        json!(null),
        StatusCode::OK,
    )
    .await;
    assert_eq!(student_items.as_array().unwrap().len(), 1);
    assert_eq!(student_items[0]["public_id"], item_id);
    let roster = format!("{items}/{item_id}/students");
    assignment_request(
        &app,
        Method::GET,
        &roster,
        &student_cookie,
        json!(null),
        StatusCode::FORBIDDEN,
    )
    .await;
    let roster = assignment_request(
        &app,
        Method::GET,
        &roster,
        &teacher_cookie,
        json!(null),
        StatusCode::OK,
    )
    .await;
    let assigned_student = roster[0]["public_id"].as_str().unwrap();
    let evaluation_url = format!("{items}/{item_id}/evaluate");
    let mut evaluation = json!({"student_public_id":assigned_student,"status":"ACHIEVED","feedback":"Đã hoàn thành bài mẫu.","is_published":false});
    assignment_request(
        &app,
        Method::POST,
        &evaluation_url,
        &teacher_cookie,
        evaluation.clone(),
        StatusCode::OK,
    )
    .await;
    let student_items = assignment_request(
        &app,
        Method::GET,
        &items,
        &student_cookie,
        json!(null),
        StatusCode::OK,
    )
    .await;
    assert!(student_items[0]["my_feedback"].is_null());
    evaluation["is_published"] = json!(true);
    assignment_request(
        &app,
        Method::POST,
        &evaluation_url,
        &teacher_cookie,
        evaluation,
        StatusCode::OK,
    )
    .await;
    let student_items = assignment_request(
        &app,
        Method::GET,
        &items,
        &student_cookie,
        json!(null),
        StatusCode::OK,
    )
    .await;
    assert_eq!(student_items[0]["my_feedback"], "Đã hoàn thành bài mẫu.");
    let matrix = format!("{roadmap}/{phase_id}/matrix");
    let batch = format!("{items}/{item_id}/evaluate-batch");
    let body = json!({"evaluations":[{"student_public_id":assigned_student, "status":"EXCELLENT",
        "score":"100", "feedback":"Nội dung hàng loạt"}]});
    assignment_request(
        &app,
        Method::GET,
        &matrix,
        &student_cookie,
        Value::Null,
        StatusCode::FORBIDDEN,
    )
    .await;
    assignment_request(
        &app,
        Method::POST,
        &batch,
        &student_cookie,
        body.clone(),
        StatusCode::FORBIDDEN,
    )
    .await;
    let updated = assignment_request(
        &app,
        Method::POST,
        &batch,
        &teacher_cookie,
        body,
        StatusCode::OK,
    )
    .await;
    assert_eq!(updated["evaluated_count"], 1);
    let report = assignment_request(
        &app,
        Method::GET,
        &matrix,
        &teacher_cookie,
        Value::Null,
        StatusCode::OK,
    )
    .await;
    let evaluation = report["rows"][0]["items"]
        .as_array()
        .unwrap()
        .iter()
        .find(|cell| cell["item_public_id"] == item_id)
        .unwrap();
    assert_eq!(evaluation["status"], "EXCELLENT");
    assert_eq!(evaluation["feedback"], "Đã hoàn thành bài mẫu.");
    let progress = assignment_request(
        &app,
        Method::GET,
        &format!("{roadmap}/my-progress"),
        &student_cookie,
        json!(null),
        StatusCode::OK,
    )
    .await;
    assert_eq!(progress["progress_percent"], 100);
    let duplicate = assignment_request(
        &app,
        Method::POST,
        &format!("{roadmap}/sub-items/{item_id}/duplicate"),
        &teacher_cookie,
        Value::Null,
        StatusCode::OK,
    )
    .await;
    let duplicate = duplicate.as_str().unwrap();
    let duplicated_students = assignment_request(
        &app,
        Method::GET,
        &format!("{roadmap}/sub-items/{duplicate}/students"),
        &teacher_cookie,
        Value::Null,
        StatusCode::OK,
    )
    .await;
    assert_eq!(duplicated_students[0]["public_id"], assigned_student);
    assert_eq!(duplicated_students[0]["status"], "NOT_ASSESSED");
    assert!(duplicated_students[0]["feedback"].is_null());
    let order_path = format!("{roadmap}/phases/{phase_id}/sub-items/reorder");
    assignment_request(
        &app,
        Method::PATCH,
        &order_path,
        &teacher_cookie,
        json!({"public_ids":[duplicate,item_id]}),
        StatusCode::UNPROCESSABLE_ENTITY,
    )
    .await;
    assignment_request(
        &app,
        Method::PATCH,
        &order_path,
        &teacher_cookie,
        json!({"public_ids":[duplicate,item_id,unassigned_item["public_id"]]}),
        StatusCode::OK,
    )
    .await;
    let ordered = assignment_request(
        &app,
        Method::GET,
        &items,
        &teacher_cookie,
        Value::Null,
        StatusCode::OK,
    )
    .await;
    assert_eq!(ordered[0]["public_id"], duplicate);
    let duplicate_path = format!("{roadmap}/sub-items/{duplicate}");
    let change =
        json!({"title":"Bản sao đã ẩn","is_active":false,"student_public_ids":[assigned_student]});
    assignment_request(
        &app,
        Method::PATCH,
        &duplicate_path,
        &student_cookie,
        change.clone(),
        StatusCode::FORBIDDEN,
    )
    .await;
    assignment_request(
        &app,
        Method::PATCH,
        &duplicate_path,
        &teacher_cookie,
        change,
        StatusCode::OK,
    )
    .await;
    let student_items = assignment_request(
        &app,
        Method::GET,
        &items,
        &student_cookie,
        Value::Null,
        StatusCode::OK,
    )
    .await;
    assert_eq!(student_items.as_array().unwrap().len(), 1);
    assert_eq!(student_items[0]["public_id"], item_id);
    assert_eq!(student_items[0]["my_feedback"], "Đã hoàn thành bài mẫu.");

    let group = assignment_request(
        &app,
        Method::POST,
        "/api/v1/question-groups",
        &teacher_cookie,
        json!({"title":"Điền từ theo đoạn","group_type":"CLOZE","content":"Loài chim có [[1]]."}),
        StatusCode::OK,
    )
    .await;
    let cloze_question = json!({"question_type":"FILL_BLANK","content":"Chỗ trống thứ nhất",
        "group_public_id":group["public_id"],"blank_number":1,"options":[{"content":"cánh","is_correct":true}]});
    assignment_request(
        &app,
        Method::POST,
        "/api/v1/questions",
        &teacher_cookie,
        cloze_question.clone(),
        StatusCode::OK,
    )
    .await;
    assignment_request(
        &app,
        Method::POST,
        "/api/v1/questions",
        &teacher_cookie,
        cloze_question,
        StatusCode::CONFLICT,
    )
    .await;

    // 3. Teacher creates question + quiz + assigns to class
    let res = app
        .clone()
        .oneshot(
            Request::builder()
                .method(Method::POST)
                .uri("/api/v1/questions")
                .header(header::CONTENT_TYPE, "application/json")
                .header(header::COOKIE, &teacher_cookie)
                .header("x-csrf-token", csrf_header(&app, &teacher_cookie).await)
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
    let group_pub = easyconnect_server::shared::new_public_id();
    let group_id = sqlx::query(
        "INSERT INTO question_groups (public_id, owner_teacher_id, title, type, content, created_at, updated_at)
         SELECT ?, owner_teacher_id, 'Đoạn đọc', 'SHARED_CONTENT', 'Nội dung dùng chung', NOW(), NOW()
         FROM questions WHERE public_id = ?",
    )
    .bind(&group_pub)
    .bind(&q_pub)
    .execute(&db)
    .await
    .unwrap()
    .last_insert_id();
    sqlx::query("UPDATE questions SET question_group_id = ?, group_order = 1 WHERE public_id = ?")
        .bind(group_id)
        .bind(&q_pub)
        .execute(&db)
        .await
        .unwrap();

    let res = app
        .clone()
        .oneshot(
            Request::builder()
                .method(Method::POST)
                .uri("/api/v1/quizzes")
                .header(header::CONTENT_TYPE, "application/json")
                .header(header::COOKIE, &teacher_cookie)
                .header("x-csrf-token", csrf_header(&app, &teacher_cookie).await)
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

    let open_at = chrono::Utc::now() + chrono::Duration::minutes(4);
    let close_at = open_at + chrono::Duration::minutes(2);
    let settings = json!({
        "quiz_public_id": quiz_pub,
        "class_public_id": class_pub,
        "duration_minutes": 15,
        "attempt_limit": 1,
        "open_at": open_at,
        "close_at": close_at,
        "shuffle_questions": true,
        "shuffle_options": true,
        "show_score_policy": "IMMEDIATELY",
        "show_answer_policy": "IMMEDIATELY"
    });
    let mut invalid_settings = settings.clone();
    invalid_settings["close_at"] = json!(open_at);
    assignment_request(
        &app,
        Method::POST,
        "/api/v1/quiz-assignments",
        &teacher_cookie,
        invalid_settings,
        StatusCode::UNPROCESSABLE_ENTITY,
    )
    .await;
    let result = assignment_request(
        &app,
        Method::POST,
        "/api/v1/quiz-assignments",
        &teacher_cookie,
        settings,
        StatusCode::OK,
    )
    .await;
    let assign_pub = result["assignment_public_id"].as_str().unwrap().to_string();
    let policies: (String, String) = sqlx::query_as(
        "SELECT show_score_policy, show_answer_policy FROM quiz_assignments WHERE public_id = ?",
    )
    .bind(&assign_pub)
    .fetch_one(&db)
    .await
    .unwrap();
    assert_eq!(policies, ("IMMEDIATELY".into(), "IMMEDIATELY".into()));
    assignment_request(
        &app,
        Method::POST,
        &format!("/api/v1/attempts/start/{assign_pub}"),
        &student_cookie,
        Value::Null,
        StatusCode::FORBIDDEN,
    )
    .await;
    sqlx::query("UPDATE quiz_assignments SET open_at = UTC_TIMESTAMP() - INTERVAL 1 MINUTE WHERE public_id = ?")
        .bind(&assign_pub).execute(&db).await.unwrap();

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
                    .header("x-csrf-token", csrf_header(&app, &student_cookie).await)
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
                .header("x-csrf-token", csrf_header(&app, &teacher_cookie).await)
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
                .header("x-csrf-token", csrf_header(&app, &student_cookie).await)
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::OK);
    let start_body = read_json(res).await;
    let group = &start_body["data"]["questions"][0]["group"];
    assert_eq!(group["content"], "Nội dung dùng chung");
    assert!(easyconnect_server::shared::is_valid_public_id(
        group["public_id"].as_str().unwrap()
    ));
    assert_ne!(group["public_id"], group_pub);
    sqlx::query("UPDATE question_groups SET content = 'Nội dung mới' WHERE id = ?")
        .bind(group_id)
        .execute(&db)
        .await
        .unwrap();
    let expiry = chrono::NaiveDateTime::parse_from_str(
        start_body["data"]["expires_at"].as_str().unwrap(),
        "%Y-%m-%d %H:%M:%S",
    )
    .unwrap();
    assert_eq!(expiry.and_utc().timestamp(), close_at.timestamp());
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
                .header("x-csrf-token", csrf_header(&app, &student_cookie).await)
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
    assert_eq!(resumed["questions"][0]["group"], *group);

    let res = app
        .clone()
        .oneshot(
            Request::builder()
                .method(Method::POST)
                .uri(format!("/api/v1/attempts/{attempt_pub}/submit"))
                .header(header::COOKIE, &student_cookie)
                .header("x-csrf-token", csrf_header(&app, &student_cookie).await)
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
                .header("x-csrf-token", csrf_header(&app, &student_cookie).await)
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
    assert_eq!(result["questions"][0]["group"], *group);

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
                .header("x-csrf-token", csrf_header(&app, &teacher_cookie).await)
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
    assert_eq!(analytics["recent_attempts"][0]["public_id"], attempt_pub);

    // 7. Teacher reads paginated gradebook (25/page)
    let res = app
        .clone()
        .oneshot(
            Request::builder()
                .uri(format!(
                    "/api/v1/classes/{class_pub}/gradebook?page=1&per_page=25"
                ))
                .header(header::COOKIE, &teacher_cookie)
                .header("x-csrf-token", csrf_header(&app, &teacher_cookie).await)
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::OK);
    let gb = read_json(res).await;
    assert_eq!(gb["meta"]["total"], 1);
    assert_eq!(gb["data"][0]["completed_quizzes"], 1);
    let details = assignment_request(
        &app,
        Method::GET,
        &format!("/api/v1/classes/{class_pub}/gradebook/details"),
        &teacher_cookie,
        Value::Null,
        StatusCode::OK,
    )
    .await;
    let column = details["headers"]
        .as_array()
        .unwrap()
        .iter()
        .position(|header| header["public_id"] == assign_pub && header["kind"] == "QUIZ")
        .unwrap();
    assert_eq!(details["rows"][0]["cells"][column]["score"], "4.50");
    assert_eq!(
        details["rows"][0]["overall_average"]
            .as_str()
            .unwrap()
            .parse::<f64>()
            .unwrap(),
        9.0
    );

    let fill = assignment_request(
        &app,
        Method::POST,
        "/api/v1/questions",
        &teacher_cookie,
        json!({"question_type":"FILL_BLANK","content":"Nhập tên thủ đô","default_score":"2.00",
            "options":[{"content":"Hà Nội","is_correct":true}]}),
        StatusCode::OK,
    )
    .await;
    let essay = assignment_request(
        &app, Method::POST, "/api/v1/questions", &teacher_cookie,
        json!({"question_type":"ESSAY","content":"Giải thích câu trả lời","default_score":"3.00","options":[]}), StatusCode::OK,
    ).await;
    let written_quiz = assignment_request(
        &app, Method::POST, "/api/v1/quizzes", &teacher_cookie,
        json!({"title":"Đề có câu trả lời viết","question_public_ids":[fill["public_id"], essay["public_id"]]}), StatusCode::OK,
    ).await;
    let assigned = assignment_request(
        &app,
        Method::POST,
        "/api/v1/quiz-assignments",
        &teacher_cookie,
        json!({"quiz_public_id":written_quiz["public_id"],"class_public_id":class_pub}),
        StatusCode::OK,
    )
    .await;
    let start_path = format!(
        "/api/v1/attempts/start/{}",
        assigned["assignment_public_id"].as_str().unwrap()
    );
    let written = assignment_request(
        &app,
        Method::POST,
        &start_path,
        &student_cookie,
        Value::Null,
        StatusCode::OK,
    )
    .await;
    let written_id = written["attempt_public_id"].as_str().unwrap();
    assert_eq!(written["questions"][0]["question_type"], "FILL_BLANK");
    assert_eq!(written["questions"][0]["options"], json!([]));
    let answer_path = format!("/api/v1/attempts/{written_id}/answers");
    for (position, answer) in [(1, "  HÀ NỘI "), (2, "Giải thích bằng văn bản")] {
        assignment_request(
            &app,
            Method::POST,
            &answer_path,
            &student_cookie,
            json!({"display_order":position,"student_answer":answer}),
            StatusCode::OK,
        )
        .await;
    }
    let resumed = assignment_request(
        &app,
        Method::POST,
        &start_path,
        &student_cookie,
        Value::Null,
        StatusCode::OK,
    )
    .await;
    assert_eq!(
        resumed["questions"][1]["student_answer"],
        "Giải thích bằng văn bản"
    );
    let submitted = assignment_request(
        &app,
        Method::POST,
        &format!("/api/v1/attempts/{written_id}/submit"),
        &student_cookie,
        Value::Null,
        StatusCode::OK,
    )
    .await;
    assert!(submitted["final_score"].is_null());
    let grade_path = format!("/api/v1/attempts/{written_id}/manual-grades");
    let grade = json!({"grades":[{"display_order":2,"score":"2.50","comment":"Có lập luận."}]});
    assignment_request(
        &app,
        Method::POST,
        &grade_path,
        &student_cookie,
        grade.clone(),
        StatusCode::FORBIDDEN,
    )
    .await;
    let graded = assignment_request(
        &app,
        Method::POST,
        &grade_path,
        &teacher_cookie,
        grade,
        StatusCode::OK,
    )
    .await;
    assert_eq!(graded["final_score"], "4.50");
    let review = assignment_request(
        &app,
        Method::GET,
        &format!("/api/v1/attempts/{written_id}/review"),
        &student_cookie,
        Value::Null,
        StatusCode::OK,
    )
    .await;
    assert_eq!(review["final_score"], "4.50");
    assert_eq!(review["questions"][1]["teacher_comment"], "Có lập luận.");

    let quick_base = format!("/api/v1/classes/{class_pub}/quick-quizzes");
    let bank_one = assignment_request(
        &app,
        Method::POST,
        "/api/v1/question-banks",
        &teacher_cookie,
        json!({"name":"Bộ đoạn đọc kiểm tra nhanh"}),
        StatusCode::OK,
    )
    .await;
    let bank_two = assignment_request(
        &app,
        Method::POST,
        "/api/v1/question-banks",
        &teacher_cookie,
        json!({"name":"Bộ câu lẻ kiểm tra nhanh"}),
        StatusCode::OK,
    )
    .await;
    let passage = assignment_request(&app, Method::POST, "/api/v1/question-groups", &teacher_cookie,
        json!({"title":"Đoạn văn kiểm tra nhanh", "group_type":"PASSAGE", "content":"Đọc văn bản rồi trả lời hai câu hỏi."}),
        StatusCode::OK).await;
    let mut grouped = Vec::new();
    for (bank, group, prefix) in [
        (&bank_one, &passage["public_id"], "Câu nhóm"),
        (&bank_two, &Value::Null, "Câu lẻ"),
    ] {
        for number in 1..=2 {
            let created = assignment_request(&app, Method::POST, "/api/v1/questions", &teacher_cookie, json!({
                "question_type":"SINGLE_CHOICE", "content": format!("{prefix} {number}"),
                "bank_public_id": bank["public_id"], "group_public_id": group,
                "options": [{"content":"Đúng", "is_correct":true}, {"content":"Sai", "is_correct":false}]
            }), StatusCode::OK).await;
            if !group.is_null() {
                grouped.push(created);
            }
        }
    }
    let open_at = chrono::Utc::now() - chrono::Duration::minutes(2);
    let close_at = chrono::Utc::now() + chrono::Duration::minutes(50);
    let mut rules = json!({"title":"Kiểm tra nhanh tích hợp", "open_at":open_at,"close_at":close_at,
        "duration_minutes":15,"attempt_limit":2,"shuffle_questions":false,"shuffle_options":false,"retake_mode":"KEEP_QUESTIONS",
        "rules":[{"bank_public_id":bank_one["public_id"],"count":1},{"bank_public_id":bank_two["public_id"],"count":1}]});
    let preview_path = format!("{quick_base}/preview");
    assignment_request(
        &app,
        Method::POST,
        &preview_path,
        &teacher_cookie,
        rules.clone(),
        StatusCode::UNPROCESSABLE_ENTITY,
    )
    .await;
    rules["rules"][0]["count"] = json!(2);
    assignment_request(
        &app,
        Method::POST,
        &preview_path,
        &student_cookie,
        rules.clone(),
        StatusCode::FORBIDDEN,
    )
    .await;
    let preview = assignment_request(
        &app,
        Method::POST,
        &preview_path,
        &teacher_cookie,
        rules.clone(),
        StatusCode::OK,
    )
    .await;
    assert_eq!(preview.as_array().unwrap().len(), 3);
    assert_eq!(preview[0]["options"][0]["is_correct"], true);
    let quick = assignment_request(
        &app,
        Method::POST,
        &quick_base,
        &teacher_cookie,
        rules,
        StatusCode::OK,
    )
    .await;
    let quick_start = format!(
        "/api/v1/attempts/start/{}",
        quick["assignment_public_id"].as_str().unwrap()
    );
    let override_path = format!(
        "/api/v1/quiz-assignments/{}/overrides",
        quick["assignment_public_id"].as_str().unwrap()
    );
    let override_data =
        json!({"student_public_id":assigned_student,"extra_minutes":5,"extra_attempts":1});
    assignment_request(
        &app,
        Method::POST,
        &override_path,
        &student_cookie,
        override_data.clone(),
        StatusCode::FORBIDDEN,
    )
    .await;
    assignment_request(
        &app,
        Method::POST,
        &override_path,
        &teacher_cookie,
        json!({"student_public_id":new_public_id(),"extra_minutes":5}),
        StatusCode::NOT_FOUND,
    )
    .await;
    assignment_request(
        &app,
        Method::POST,
        &override_path,
        &teacher_cookie,
        override_data,
        StatusCode::OK,
    )
    .await;
    let overrides = assignment_request(
        &app,
        Method::GET,
        &override_path,
        &teacher_cookie,
        Value::Null,
        StatusCode::OK,
    )
    .await;
    assert_eq!(overrides[0]["duration_minutes"], 20);
    assert_eq!(overrides[0]["attempt_limit"], 3);
    let first = assignment_request(
        &app,
        Method::POST,
        &quick_start,
        &student_cookie,
        Value::Null,
        StatusCode::OK,
    )
    .await;
    let first_questions = first["questions"].as_array().unwrap();
    assert_eq!(first["remaining_seconds"], 1200);
    assignment_request(
        &app,
        Method::POST,
        &override_path,
        &teacher_cookie,
        json!({"student_public_id":assigned_student,"extra_minutes":10}),
        StatusCode::OK,
    )
    .await;
    let resumed = assignment_request(
        &app,
        Method::POST,
        &quick_start,
        &student_cookie,
        Value::Null,
        StatusCode::OK,
    )
    .await;
    assert_eq!(resumed["expires_at"], first["expires_at"]);
    assert_eq!(first_questions.len(), 3);
    assert_eq!(first_questions[0]["content"], "Câu nhóm 1");
    assert_eq!(first_questions[1]["content"], "Câu nhóm 2");
    assert_eq!(first_questions[0]["group"], first_questions[1]["group"]);
    assert_eq!(first_questions[0]["score"], "3.33");
    assert!(first_questions[0]["options"][0].get("is_correct").is_none());
    let first_id = first["attempt_public_id"].as_str().unwrap();
    let submitted = assignment_request(
        &app,
        Method::POST,
        &format!("/api/v1/attempts/{first_id}/submit"),
        &student_cookie,
        Value::Null,
        StatusCode::OK,
    )
    .await;
    assert!(submitted["final_score"].is_null());
    let second_attempt = assignment_request(
        &app,
        Method::POST,
        &quick_start,
        &student_cookie,
        Value::Null,
        StatusCode::OK,
    )
    .await;
    assert_eq!(second_attempt["attempt_number"], 2);
    assert_eq!(
        second_attempt["questions"][2]["content"],
        first_questions[2]["content"]
    );
    let protected = grouped[0]["public_id"].as_str().unwrap();
    assignment_request(
        &app,
        Method::DELETE,
        &format!("/api/v1/questions/{protected}"),
        &teacher_cookie,
        Value::Null,
        StatusCode::CONFLICT,
    )
    .await;
    assignment_request(
        &app,
        Method::DELETE,
        &duplicate_path,
        &student_cookie,
        Value::Null,
        StatusCode::FORBIDDEN,
    )
    .await;
    assignment_request(
        &app,
        Method::DELETE,
        &duplicate_path,
        &teacher_cookie,
        Value::Null,
        StatusCode::OK,
    )
    .await;
    let extra_phase = format!("{roadmap}/{}", second["public_id"].as_str().unwrap());
    assignment_request(
        &app,
        Method::DELETE,
        &extra_phase,
        &teacher_cookie,
        Value::Null,
        StatusCode::OK,
    )
    .await;
    let remaining = assignment_request(
        &app,
        Method::GET,
        &roadmap,
        &student_cookie,
        Value::Null,
        StatusCode::OK,
    )
    .await;
    assert_eq!(remaining.as_array().unwrap().len(), 1);
    assert_eq!(remaining[0]["sort_order"], 1);

    let removal = format!("/api/v1/classes/{class_pub}/students/{assigned_student}/remove");
    assignment_request(
        &app,
        Method::POST,
        &removal,
        &student_cookie,
        json!(null),
        StatusCode::FORBIDDEN,
    )
    .await;
    assignment_request(
        &app,
        Method::POST,
        &removal,
        &teacher_cookie,
        json!(null),
        StatusCode::OK,
    )
    .await;
    assignment_request(
        &app,
        Method::GET,
        &format!("/api/v1/classes/{class_pub}"),
        &student_cookie,
        json!(null),
        StatusCode::NOT_FOUND,
    )
    .await;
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

    let mut service_config = AppConfig::for_testing(String::new());
    service_config.google_drive_enabled = true;
    service_config.google_drive_teacher_client_id = Some("synthetic-client".into());
    service_config.google_drive_teacher_client_secret = Some("synthetic-secret".into());
    service_config.google_drive_teacher_redirect_uri =
        Some("http://127.0.0.1:18091/auth/google/drive/callback".into());
    service_config.token_encryption_key =
        Some(base64::engine::general_purpose::STANDARD.encode([17; 32]));
    let push_private = URL_SAFE_NO_PAD.encode([3; 32]);
    let push_key = sad_web_push::VapidSignatureBuilder::from_base64_no_sub(&push_private).unwrap();
    let push_public = URL_SAFE_NO_PAD.encode(push_key.get_public_key());
    service_config.web_push_enabled = true;
    service_config.web_push_public_key = Some(push_public.clone());
    service_config.web_push_private_key = Some(push_private);
    service_config.web_push_subject = Some("mailto:fixture@example.invalid".into());
    let service_app = build_router(AppState {
        config: Arc::new(service_config),
        db: db.clone(),
        metrics: Arc::new(AppMetrics::default()),
    });
    let config = assignment_request(
        &service_app,
        Method::GET,
        "/api/v1/notifications/push-config",
        &s_cookie,
        json!(null),
        StatusCode::OK,
    )
    .await;
    assert_eq!(config["vapid_public_key"], push_public);
    let endpoint = format!("https://fcm.googleapis.com/fcm/send/fixture-{suffix}");
    let subscription = json!({"endpoint":endpoint, "public_key":push_public,
        "auth_token":URL_SAFE_NO_PAD.encode([7; 16])});
    let subscribed = assignment_request(
        &service_app,
        Method::POST,
        "/api/v1/notifications/push-subscribe",
        &s_cookie,
        subscription.clone(),
        StatusCode::OK,
    )
    .await;
    let same = assignment_request(
        &service_app,
        Method::POST,
        "/api/v1/notifications/push-subscribe",
        &s_cookie,
        subscription,
        StatusCode::OK,
    )
    .await;
    assert_eq!(subscribed, same);
    let unsubscribe = json!({"endpoint":endpoint});
    assignment_request(
        &service_app,
        Method::POST,
        "/api/v1/notifications/push-unsubscribe",
        &t_cookie,
        unsubscribe.clone(),
        StatusCode::OK,
    )
    .await;
    let remaining: i64 =
        sqlx::query_scalar("SELECT COUNT(*) FROM push_subscriptions WHERE public_id = ?")
            .bind(subscribed["public_id"].as_str())
            .fetch_one(&db)
            .await
            .unwrap();
    assert_eq!(remaining, 1);
    assignment_request(
        &service_app,
        Method::POST,
        "/api/v1/notifications/push-unsubscribe",
        &s_cookie,
        unsubscribe,
        StatusCode::OK,
    )
    .await;
    let auth_url = assignment_request(
        &service_app,
        Method::GET,
        "/api/v1/google-drive/auth-url",
        &t_cookie,
        json!(null),
        StatusCode::OK,
    )
    .await;
    assert!(
        auth_url["authorization_url"]
            .as_str()
            .unwrap()
            .contains("code_challenge_method=S256")
    );
    assignment_request(
        &service_app,
        Method::POST,
        "/api/v1/google-drive/callback",
        &t_cookie,
        json!({"code":"no-network-code","state":auth_url["state"]}),
        StatusCode::UNAUTHORIZED,
    )
    .await;

    let boundary = "easyconnect-text-exam";
    let import_file = format!(
        "--{boundary}\r\nContent-Disposition: form-data; name=\"file\"; filename=\"sample.txt\"\r\n\r\nCâu 1. Hai cộng hai?\nA. 3\nB. 4\nĐáp án: B\r\n--{boundary}--\r\n"
    );
    let uploaded = app
        .clone()
        .oneshot(
            Request::builder()
                .method(Method::POST)
                .uri("/api/v1/exam-imports/upload")
                .header(header::COOKIE, &t_cookie)
                .header("x-csrf-token", csrf_header(&app, &t_cookie).await)
                .header(
                    header::CONTENT_TYPE,
                    format!("multipart/form-data; boundary={boundary}"),
                )
                .body(Body::from(import_file))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(uploaded.status(), StatusCode::OK);
    let uploaded = read_json(uploaded).await;
    let import_id = uploaded["data"]["public_id"].as_str().unwrap();
    let draft_path = format!("/api/v1/exam-imports/{import_id}");
    assert_eq!(
        uploaded["data"]["draft"]["questions"][0]["answer_verified"],
        false
    );
    let mut questions = uploaded["data"]["draft"]["questions"].clone();
    if let Some(options) = questions[0]["options"].as_array_mut() {
        for (index, option) in options.iter_mut().enumerate() {
            option["is_correct"] = json!(index == 1);
        }
    }
    let commit_path = format!("{draft_path}/commit");
    assignment_request(
        &app,
        Method::POST,
        &format!("{commit_path}?revision=1"),
        &t_cookie,
        json!(null),
        StatusCode::UNPROCESSABLE_ENTITY,
    )
    .await;
    questions[0]["answer_verified"] = json!(true);
    let edit = json!({"quiz_title": "Đề nhập đã duyệt", "questions": questions, "revision": 1});
    let saved = assignment_request(
        &app,
        Method::PUT,
        &draft_path,
        &t_cookie,
        edit.clone(),
        StatusCode::OK,
    )
    .await;
    assert_eq!(saved["revision"], 2);
    assignment_request(
        &app,
        Method::PUT,
        &draft_path,
        &t_cookie,
        edit,
        StatusCode::CONFLICT,
    )
    .await;
    assignment_request(
        &app,
        Method::POST,
        &format!("{commit_path}?revision=1"),
        &t_cookie,
        json!(null),
        StatusCode::CONFLICT,
    )
    .await;
    let committed = assignment_request(
        &app,
        Method::POST,
        &format!("{commit_path}?revision=2"),
        &t_cookie,
        json!(null),
        StatusCode::OK,
    )
    .await;
    assert_eq!(committed["questions_imported"], 1);
    let retry = assignment_request(
        &app,
        Method::POST,
        &format!("{commit_path}?revision=2"),
        &t_cookie,
        json!(null),
        StatusCode::OK,
    )
    .await;
    assert_eq!(retry, committed);
    assignment_request(
        &app,
        Method::DELETE,
        &format!("{draft_path}?revision=2"),
        &t_cookie,
        json!(null),
        StatusCode::CONFLICT,
    )
    .await;

    // Update profile name + inspect security state
    let res = app
        .clone()
        .oneshot(
            Request::builder()
                .method(Method::PATCH)
                .uri("/api/v1/me/name")
                .header(header::CONTENT_TYPE, "application/json")
                .header(header::COOKIE, &t_cookie)
                .header("x-csrf-token", csrf_header(&app, &t_cookie).await)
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
                .header("x-csrf-token", csrf_header(&app, &t_cookie).await)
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
                .header("x-csrf-token", csrf_header(&app, &t_cookie).await)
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
                .header("x-csrf-token", csrf_header(&app, &t_cookie).await)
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
                .header("x-csrf-token", csrf_header(&app, &s_cookie).await)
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
                .header("x-csrf-token", csrf_header(&app, &t_cookie).await)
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

    let created_comment = read_json(res).await;
    let comment_path = format!("/api/v1/classes/{cls_pub}/comments");
    let revised = assignment_request(
        &app, Method::POST, &comment_path, &t_cookie,
        json!({"student_public_id":s_pub,"period_type":"MONTHLY","period_key":"2026-11","comment":"Nội dung nhận xét đã cập nhật"}),
        StatusCode::OK,
    ).await;
    assert_eq!(revised["public_id"], created_comment["data"]["public_id"]);
    let res = app
        .clone()
        .oneshot(
            Request::builder()
                .uri(format!("/api/v1/classes/{cls_pub}/comments"))
                .header(header::COOKIE, &s_cookie)
                .header("x-csrf-token", csrf_header(&app, &s_cookie).await)
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::OK);
    let comments = read_json(res).await;
    assert_eq!(comments["data"].as_array().unwrap().len(), 1);
    assert_eq!(
        comments["data"][0]["comment"],
        "Nội dung nhận xét đã cập nhật"
    );
    let notifications = assignment_request(
        &app,
        Method::GET,
        "/api/v1/notifications",
        &s_cookie,
        Value::Null,
        StatusCode::OK,
    )
    .await;
    let action = format!("/student/classes/{cls_pub}?tab=comments");
    let notices: Vec<_> = notifications
        .as_array()
        .unwrap()
        .iter()
        .filter(|row| row["action_url"] == action)
        .collect();
    assert_eq!(notices.len(), 1);
    assert_eq!(notices[0]["title"], "Nhận xét mới từ giáo viên");
    assert!(
        !notices[0]["body"]
            .as_str()
            .unwrap()
            .contains("Nội dung nhận xét")
    );
    let bulk_path = format!("{comment_path}/bulk");
    let bulk_body = json!({
        "period_type": "CUSTOM", "period_key": "phase-qa",
        "comments": [
            {"student_public_id": s_pub, "comment": "Nhận xét theo đợt"},
            {"student_public_id": new_public_id(), "comment": "Ngoài lớp"}
        ]
    });
    assignment_request(
        &app,
        Method::POST,
        &bulk_path,
        &s_cookie,
        bulk_body.clone(),
        StatusCode::FORBIDDEN,
    )
    .await;
    let saved = assignment_request(
        &app,
        Method::POST,
        &bulk_path,
        &t_cookie,
        bulk_body,
        StatusCode::OK,
    )
    .await;
    assert_eq!(saved["saved_count"], 1);
    let history_path = format!("{comment_path}/history/{s_pub}");
    let history = assignment_request(
        &app,
        Method::GET,
        &history_path,
        &t_cookie,
        Value::Null,
        StatusCode::OK,
    )
    .await;
    assert_eq!(history.as_array().unwrap().len(), 2);
    assignment_request(
        &app,
        Method::GET,
        &history_path,
        &s_cookie,
        Value::Null,
        StatusCode::FORBIDDEN,
    )
    .await;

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
                .header("x-csrf-token", csrf_header(&app, &t_cookie).await)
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
                .header("x-csrf-token", csrf_header(&app, &t_cookie).await)
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::PARTIAL_CONTENT);
    assert_eq!(res.headers()[header::CACHE_CONTROL], "private, no-store");
    assert_eq!(res.headers()[header::X_CONTENT_TYPE_OPTIONS], "nosniff");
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
    let token = csrf_header(&app, &t_cookie).await;
    let activate = || {
        app.clone().oneshot(
            Request::builder()
                .method(Method::POST)
                .uri(&unarchive)
                .header(header::COOKIE, &t_cookie)
                .header("x-csrf-token", &token)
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
                .header("x-csrf-token", csrf_header(&app, &s_cookie).await)
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::OK);
    assert_eq!(read_json(res).await["data"]["standalone"], true);
}

#[tokio::test]
async fn session_resists_duplicate_legacy_cookie_and_slides_expiry() {
    let Some((app, db)) = setup_app_with_db().await else {
        return;
    };

    let suffix = new_public_id().to_ascii_lowercase();
    let username = format!("sess_{}", &suffix[..12]);
    let register_res = app
        .clone()
        .oneshot(
            Request::builder()
                .method(Method::POST)
                .uri("/api/v1/auth/register")
                .header(header::CONTENT_TYPE, "application/json")
                .body(Body::from(
                    json!({
                        "name": "Session Test Teacher",
                        "username": username,
                        "password": "Password123!",
                        "role": "TEACHER"
                    })
                    .to_string(),
                ))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(register_res.status(), StatusCode::OK);

    let set_cookie = register_res
        .headers()
        .get(header::SET_COOKIE)
        .unwrap()
        .to_str()
        .unwrap()
        .to_string();
    let rust_cookie = set_cookie.split(';').next().unwrap().to_string();
    let sid = rust_cookie.strip_prefix("easyconnect_session=").unwrap();
    let legacy_laravel_cookie = "easyconnect_session=eyJpdiI6IlE5dzlIK3FIRFJ0eTJxbEdMdm1ORHc9PSIsInZhbHVlIjoiZTMxWEpFODRrTFdTVGw5In0%3D";

    // 1. Rust cookie followed by wildcard Laravel cookie (previously caused immediate 401)
    let res_rust_first = app
        .clone()
        .oneshot(
            Request::builder()
                .uri("/api/v1/auth/session")
                .header(
                    header::COOKIE,
                    format!("{rust_cookie}; {legacy_laravel_cookie}"),
                )
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(res_rust_first.status(), StatusCode::OK);

    // 2. Wildcard Laravel cookie followed by Rust cookie
    let res_laravel_first = app
        .clone()
        .oneshot(
            Request::builder()
                .uri("/api/v1/auth/session")
                .header(
                    header::COOKIE,
                    format!("{legacy_laravel_cookie}; {rust_cookie}"),
                )
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(res_laravel_first.status(), StatusCode::OK);

    // 3. Sliding session refresh extends expires_at and re-issues Set-Cookie after 5+ min activity gap
    let before_expires: chrono::NaiveDateTime =
        sqlx::query_scalar("SELECT expires_at FROM ec_sessions WHERE id = ?")
            .bind(sid)
            .fetch_one(&db)
            .await
            .unwrap();

    sqlx::query(
        "UPDATE ec_sessions
         SET last_activity_at = UTC_TIMESTAMP() - INTERVAL 10 MINUTE,
             expires_at = UTC_TIMESTAMP() + INTERVAL 100 MINUTE
         WHERE id = ?",
    )
    .bind(sid)
    .execute(&db)
    .await
    .unwrap();

    let shrunk_expires: chrono::NaiveDateTime =
        sqlx::query_scalar("SELECT expires_at FROM ec_sessions WHERE id = ?")
            .bind(sid)
            .fetch_one(&db)
            .await
            .unwrap();
    assert!(shrunk_expires < before_expires);

    let res_slid = app
        .clone()
        .oneshot(
            Request::builder()
                .uri("/api/v1/auth/session")
                .header(header::COOKIE, &rust_cookie)
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(res_slid.status(), StatusCode::OK);
    let refreshed_cookie = res_slid
        .headers()
        .get(header::SET_COOKIE)
        .and_then(|v| v.to_str().ok())
        .unwrap_or("");
    assert!(
        refreshed_cookie.starts_with("easyconnect_session="),
        "expected sliding session Set-Cookie header, got: {refreshed_cookie}"
    );

    let after_expires: chrono::NaiveDateTime =
        sqlx::query_scalar("SELECT expires_at FROM ec_sessions WHERE id = ?")
            .bind(sid)
            .fetch_one(&db)
            .await
            .unwrap();
    assert!(
        after_expires > shrunk_expires,
        "expected expires_at to slide forward: {after_expires} > {shrunk_expires}"
    );
}

#[tokio::test]
async fn migrated_ai_knowledge_endpoints_and_deployment_ai_summary() {
    let Some((app, db)) = setup_app_with_db().await else {
        eprintln!("SKIPPING MySQL integration test (staging DB unavailable)");
        return;
    };

    // 1. /llms.txt and /llms-full.txt serve standalone Vietnamese AI knowledge with zero EasyCheck leaks
    let llms_res = app
        .clone()
        .oneshot(
            Request::builder()
                .uri("/llms.txt")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(llms_res.status(), StatusCode::OK);
    assert_eq!(
        llms_res
            .headers()
            .get(header::CONTENT_TYPE)
            .and_then(|v| v.to_str().ok()),
        Some("text/markdown; charset=utf-8")
    );
    assert_eq!(
        llms_res
            .headers()
            .get(header::CACHE_CONTROL)
            .and_then(|v| v.to_str().ok()),
        Some("public, max-age=3600")
    );
    let llms_text = String::from_utf8(
        llms_res
            .into_body()
            .collect()
            .await
            .unwrap()
            .to_bytes()
            .to_vec(),
    )
    .unwrap();

    let llms_full_res = app
        .clone()
        .oneshot(
            Request::builder()
                .uri("/llms-full.txt")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(llms_full_res.status(), StatusCode::OK);
    let llms_full_text = String::from_utf8(
        llms_full_res
            .into_body()
            .collect()
            .await
            .unwrap()
            .to_bytes()
            .to_vec(),
    )
    .unwrap();
    assert_ne!(
        llms_full_text, llms_text,
        "/llms-full.txt must serve the dedicated full knowledge base, not an alias of /llms.txt"
    );
    assert!(llms_full_text.contains("## 1. Định Nghĩa & Định Danh Thực Thể"));
    assert!(llms_full_text.contains("## 2. Câu Hỏi Thường Gặp Cốt Lõi Dành Cho AI"));
    assert!(llms_full_text.contains("Authoritative Server Timer"));

    // 2. GET / with Accept: text/markdown returns standalone Markdown representation
    let md_res = app
        .clone()
        .oneshot(
            Request::builder()
                .uri("/")
                .header(header::ACCEPT, "text/markdown")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(md_res.status(), StatusCode::OK);
    assert_eq!(
        md_res
            .headers()
            .get(header::CONTENT_TYPE)
            .and_then(|v| v.to_str().ok()),
        Some("text/markdown; charset=utf-8")
    );
    assert!(
        md_res
            .headers()
            .get_all(header::VARY)
            .iter()
            .any(|v| v.to_str().unwrap_or("").contains("Accept"))
    );
    let md_text = String::from_utf8(
        md_res
            .into_body()
            .collect()
            .await
            .unwrap()
            .to_bytes()
            .to_vec(),
    )
    .unwrap();
    assert!(md_text.contains("# EasyConnect — Classroom management"));
    assert!(md_text.contains("/llms-full.txt"));

    for doc in [&llms_text, &llms_full_text, &md_text] {
        for forbidden in [
            "api.easycheck.io.vn",
            "student_connection_codes",
            "EC-XXXX-XXXX",
            "/phu-huynh",
            "/easyconnect-va-easycheck",
            "/diem-danh",
            "/hoc-phi",
        ] {
            assert!(
                !doc.contains(forbidden),
                "AI knowledge document leaked forbidden EasyCheck reference: {forbidden}"
            );
        }
    }

    // 3. /api/v1/admin/deployments preserves legacy deployments.ai_summary & enforces RBAC + ULID-only output
    let suffix = ulid::Ulid::new().to_string().to_ascii_lowercase();
    let teacher_user = format!("ai_dep_t_{}", &suffix[18..]);
    let admin_user = format!("ai_dep_a_{}", &suffix[18..]);
    let dep_pub_id = ulid::Ulid::new().to_string();
    let expected_summary = format!("Tóm tắt AI kiểm thử {suffix}");

    let register_user = |username: String| {
        let app = app.clone();
        async move {
            let res = app
                .oneshot(
                    Request::builder()
                        .method(Method::POST)
                        .uri("/api/v1/auth/register")
                        .header(header::CONTENT_TYPE, "application/json")
                        .body(Body::from(
                            json!({
                                "name": "Người dùng kiểm thử AI",
                                "username": username,
                                "password": "AiMigration@2026",
                                "role": "TEACHER"
                            })
                            .to_string(),
                        ))
                        .unwrap(),
                )
                .await
                .unwrap();
            assert_eq!(res.status(), StatusCode::OK);
            res.headers()
                .get(header::SET_COOKIE)
                .unwrap()
                .to_str()
                .unwrap()
                .split(';')
                .next()
                .unwrap()
                .to_string()
        }
    };

    let teacher_cookie = register_user(teacher_user).await;
    let admin_cookie = register_user(admin_user.clone()).await;

    sqlx::query("UPDATE users SET default_role = 'ADMIN' WHERE username = ?")
        .bind(&admin_user)
        .execute(&db)
        .await
        .unwrap();

    // Non-admin must be rejected (403)
    let forbidden_res = app
        .clone()
        .oneshot(
            Request::builder()
                .uri("/api/v1/admin/deployments")
                .header(header::COOKIE, &teacher_cookie)
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(forbidden_res.status(), StatusCode::FORBIDDEN);

    sqlx::query(
        "INSERT INTO deployments (public_id, environment, branch, previous_commit, target_commit, status, risk_level, ai_summary, duration, created_at, updated_at)
         VALUES (?, 'staging', 'main', '1111111111111111111111111111111111111111', '2222222222222222222222222222222222222222', 'COMPLETED', 'LOW', ?, 42, NOW(), NOW())",
    )
    .bind(&dep_pub_id)
    .bind(&expected_summary)
    .execute(&db)
    .await
    .unwrap();

    let admin_res = app
        .clone()
        .oneshot(
            Request::builder()
                .uri("/api/v1/admin/deployments")
                .header(header::COOKIE, &admin_cookie)
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(admin_res.status(), StatusCode::OK);
    let body = read_json(admin_res).await;

    sqlx::query("DELETE FROM deployments WHERE public_id = ?")
        .bind(&dep_pub_id)
        .execute(&db)
        .await
        .unwrap();

    let rows = body["data"].as_array().expect("deployments data array");
    let matched = rows
        .iter()
        .find(|row| row["public_id"].as_str() == Some(dep_pub_id.as_str()))
        .expect("inserted deployment must appear in admin deployments list");
    assert_eq!(
        matched["ai_summary"].as_str(),
        Some(expected_summary.as_str())
    );
    assert_eq!(matched["risk_level"].as_str(), Some("LOW"));
    assert_eq!(matched["branch"].as_str(), Some("main"));
    assert_eq!(matched["environment"].as_str(), Some("staging"));
    assert_eq!(matched["duration"].as_u64(), Some(42));
    assert!(
        matched.get("id").is_none() && matched.get("started_by").is_none(),
        "must not leak internal integer IDs"
    );
}

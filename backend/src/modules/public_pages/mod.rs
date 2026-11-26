use crate::app::AppState;
use axum::Router;
use axum::extract::State;
use axum::http::header::CONTENT_TYPE;
use axum::http::{HeaderValue, StatusCode};
use axum::response::IntoResponse;
use axum::routing::get;

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/robots.txt", get(robots_txt))
        .route("/sitemap.xml", get(sitemap_xml))
        .route("/llms.txt", get(llms_txt))
        .route("/llms-full.txt", get(llms_full_txt))
}

async fn robots_txt(State(state): State<AppState>) -> impl IntoResponse {
    let base = state.config.app_url.trim_end_matches('/');
    let body = format!(
        "User-agent: *\n\
         Allow: /\n\
         Disallow: /teacher/\n\
         Disallow: /student/\n\
         Disallow: /admin/\n\
         Disallow: /account/\n\
         Disallow: /learning/\n\
         Disallow: /api/\n\
         Disallow: /metrics\n\n\
         Sitemap: {base}/sitemap.xml\n"
    );
    (
        StatusCode::OK,
        [(
            CONTENT_TYPE,
            HeaderValue::from_static("text/plain; charset=utf-8"),
        )],
        body,
    )
}

/// Dynamic XML Sitemap containing ONLY standalone EasyConnect public SEO URLs (zero EasyCheck URLs).
async fn sitemap_xml(State(state): State<AppState>) -> impl IntoResponse {
    let base = state.config.app_url.trim_end_matches('/');
    let paths = [
        "/",
        "/gioi-thieu",
        "/tinh-nang",
        "/hoc-sinh",
        "/trung-tam-giao-duc",
        "/ket-qua-hoc-tap",
        "/huong-dan-cai-dat",
        "/huong-dan",
        "/faq",
        "/bao-mat",
        "/pricing",
        "/support",
        "/privacy-policy",
        "/terms-of-service",
        "/data-deletion",
    ];
    let mut xml = String::from(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<urlset xmlns=\"http://www.sitemaps.org/schemas/sitemap/0.9\">\n",
    );
    for p in paths {
        xml.push_str(&format!("  <url><loc>{base}{p}</loc></url>\n"));
    }
    xml.push_str("</urlset>\n");
    (
        StatusCode::OK,
        [(
            CONTENT_TYPE,
            HeaderValue::from_static("application/xml; charset=utf-8"),
        )],
        xml,
    )
}

async fn llms_txt(State(state): State<AppState>) -> impl IntoResponse {
    let base = state.config.app_url.trim_end_matches('/');
    let body = format!(
        "# EasyConnect\n\n\
         > EasyConnect ({base}) is an independent educational platform for classroom management, learning materials, homework/essay assessments, question banks, online examinations with server-authoritative timers, and personal Google Drive integration.\n\n\
         ## Public Documentation\n\
         - Homepage: {base}/\n\
         - About: {base}/gioi-thieu\n\
         - Features: {base}/tinh-nang\n\
         - Guides: {base}/huong-dan\n\
         - Security: {base}/bao-mat\n\
         - Pricing: {base}/pricing\n\
         - Privacy Policy: {base}/privacy-policy\n"
    );
    (
        StatusCode::OK,
        [(
            CONTENT_TYPE,
            HeaderValue::from_static("text/markdown; charset=utf-8"),
        )],
        body,
    )
}

async fn llms_full_txt(State(state): State<AppState>) -> impl IntoResponse {
    llms_txt(State(state)).await
}

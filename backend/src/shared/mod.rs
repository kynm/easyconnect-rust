use serde::Serialize;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Instant;
use ulid::Ulid;
use utoipa::ToSchema;

/// Generate a new uppercase 26-char ULID string matching Laravel `HasPublicId`.
pub fn new_public_id() -> String {
    Ulid::new().to_string()
}

/// Validate a 26-char Crockford Base32 ULID string.
pub fn is_valid_public_id(s: &str) -> bool {
    s.len() == 26 && Ulid::from_string(s).is_ok()
}

#[derive(Debug, Serialize, ToSchema)]
pub struct ApiResponse<T: Serialize> {
    pub status: &'static str,
    pub data: T,
}

impl<T: Serialize> ApiResponse<T> {
    pub fn ok(data: T) -> Self {
        Self {
            status: "success",
            data,
        }
    }
}

#[derive(Debug, Serialize, ToSchema)]
pub struct PaginationMeta {
    pub current_page: u64,
    pub per_page: u64,
    pub total: u64,
    pub last_page: u64,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct PaginatedResponse<T: Serialize> {
    pub status: &'static str,
    pub data: Vec<T>,
    pub meta: PaginationMeta,
}

impl<T: Serialize> PaginatedResponse<T> {
    pub fn new(data: Vec<T>, current_page: u64, per_page: u64, total: u64) -> Self {
        let safe_per_page = per_page.max(1);
        let last_page = total.div_ceil(safe_per_page).max(1);
        Self {
            status: "success",
            data,
            meta: PaginationMeta {
                current_page,
                per_page: safe_per_page,
                total,
                last_page,
            },
        }
    }
}

/// Zero-PII Prometheus metrics counters for `/metrics`.
pub struct AppMetrics {
    started_at: Instant,
    pub http_requests_total: AtomicU64,
    pub http_errors_5xx_total: AtomicU64,
    pub http_active_requests: AtomicU64,
    pub exam_autosave_total: AtomicU64,
    pub exam_submit_total: AtomicU64,
}

impl Default for AppMetrics {
    fn default() -> Self {
        Self {
            started_at: Instant::now(),
            http_requests_total: AtomicU64::new(0),
            http_errors_5xx_total: AtomicU64::new(0),
            http_active_requests: AtomicU64::new(0),
            exam_autosave_total: AtomicU64::new(0),
            exam_submit_total: AtomicU64::new(0),
        }
    }
}

impl AppMetrics {
    pub fn render_prometheus(&self, db_pool_size: u32, db_pool_idle: usize) -> String {
        let uptime = self.started_at.elapsed().as_secs();
        format!(
            concat!(
                "# HELP easyconnect_process_uptime_seconds Backend process uptime in seconds\n",
                "# TYPE easyconnect_process_uptime_seconds gauge\n",
                "easyconnect_process_uptime_seconds {}\n",
                "# HELP easyconnect_http_requests_total Total HTTP requests handled\n",
                "# TYPE easyconnect_http_requests_total counter\n",
                "easyconnect_http_requests_total {}\n",
                "# HELP easyconnect_http_errors_5xx_total Total HTTP 5xx responses\n",
                "# TYPE easyconnect_http_errors_5xx_total counter\n",
                "easyconnect_http_errors_5xx_total {}\n",
                "# HELP easyconnect_http_active_requests Current in-flight HTTP requests\n",
                "# TYPE easyconnect_http_active_requests gauge\n",
                "easyconnect_http_active_requests {}\n",
                "# HELP easyconnect_db_pool_connections Current MySQL pool connections\n",
                "# TYPE easyconnect_db_pool_connections gauge\n",
                "easyconnect_db_pool_connections {}\n",
                "# HELP easyconnect_db_pool_idle Idle MySQL pool connections\n",
                "# TYPE easyconnect_db_pool_idle gauge\n",
                "easyconnect_db_pool_idle {}\n",
                "# HELP easyconnect_exam_autosave_total Total quiz autosave operations\n",
                "# TYPE easyconnect_exam_autosave_total counter\n",
                "easyconnect_exam_autosave_total {}\n",
                "# HELP easyconnect_exam_submit_total Total quiz submit operations\n",
                "# TYPE easyconnect_exam_submit_total counter\n",
                "easyconnect_exam_submit_total {}\n"
            ),
            uptime,
            self.http_requests_total.load(Ordering::Relaxed),
            self.http_errors_5xx_total.load(Ordering::Relaxed),
            self.http_active_requests.load(Ordering::Relaxed),
            db_pool_size,
            db_pool_idle,
            self.exam_autosave_total.load(Ordering::Relaxed),
            self.exam_submit_total.load(Ordering::Relaxed),
        )
    }
}

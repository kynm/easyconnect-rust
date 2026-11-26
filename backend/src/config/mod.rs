use anyhow::{Context, Result};
use std::collections::HashSet;

#[derive(Debug, Clone)]
pub struct AppConfig {
    pub app_name: String,
    pub app_env: String,
    pub host: String,
    pub port: u16,
    pub app_url: String,
    pub timezone: String,
    pub database_url: String,
    pub database_max_connections: u32,
    pub database_acquire_timeout_secs: u64,
    pub session_secret: String,
    pub session_cookie_name: String,
    pub session_lifetime_minutes: i64,
    pub session_cookie_secure: bool,
    pub token_encryption_key: Option<String>,
    pub legacy_laravel_app_key: Option<String>,
    pub system_domains: HashSet<String>,
    pub google_client_id: Option<String>,
    pub google_client_secret: Option<String>,
    pub google_redirect_uri: Option<String>,
    pub google_drive_enabled: bool,
    pub google_drive_required_local: bool,
    pub frontend_dist_dir: String,
    pub storage_dir: String,
    pub web_push_public_key: Option<String>,
    pub web_push_private_key: Option<String>,
}

impl AppConfig {
    pub fn from_env() -> Result<Self> {
        let _ = dotenvy::dotenv();

        let app_env = env_or("APP_ENV", "development");
        let host = env_or("APP_HOST", "127.0.0.1");
        let port: u16 = env_or("APP_PORT", "8091")
            .parse()
            .context("APP_PORT must be a valid u16")?;

        let database_url = std::env::var("DATABASE_URL")
            .context("DATABASE_URL environment variable is required")?;

        let database_max_connections: u32 = env_or("DATABASE_MAX_CONNECTIONS", "10")
            .parse()
            .context("DATABASE_MAX_CONNECTIONS must be a valid u32")?;

        let database_acquire_timeout_secs: u64 = env_or("DATABASE_ACQUIRE_TIMEOUT_SECS", "5")
            .parse()
            .context("DATABASE_ACQUIRE_TIMEOUT_SECS must be a valid u64")?;

        let session_secret = env_or(
            "SESSION_SECRET",
            "dev-only-insecure-session-secret-change-in-production-64chars",
        );

        let session_lifetime_minutes: i64 = env_or("SESSION_LIFETIME_MINUTES", "120")
            .parse()
            .context("SESSION_LIFETIME_MINUTES must be a valid i64")?;

        let session_cookie_secure = parse_bool(&env_or(
            "SESSION_COOKIE_SECURE",
            if app_env == "production" {
                "true"
            } else {
                "false"
            },
        ));

        let system_domains_raw = env_or(
            "SYSTEM_DOMAINS",
            "connect.easycheck.io.vn,rust.connect.easycheck.io.vn,localhost,127.0.0.1",
        );
        let system_domains = system_domains_raw
            .split(',')
            .map(|s| s.trim().to_ascii_lowercase())
            .filter(|s| !s.is_empty())
            .collect();

        Ok(Self {
            app_name: env_or("APP_NAME", "EasyConnect"),
            app_env,
            host,
            port,
            app_url: env_or("APP_URL", "http://127.0.0.1:8091"),
            timezone: env_or("APP_TIMEZONE", "Asia/Ho_Chi_Minh"),
            database_url,
            database_max_connections,
            database_acquire_timeout_secs,
            session_secret,
            session_cookie_name: env_or("SESSION_COOKIE_NAME", "easyconnect_session"),
            session_lifetime_minutes,
            session_cookie_secure,
            token_encryption_key: env_opt("TOKEN_ENCRYPTION_KEY"),
            legacy_laravel_app_key: env_opt("LEGACY_LARAVEL_APP_KEY"),
            system_domains,
            google_client_id: env_opt("GOOGLE_CLIENT_ID"),
            google_client_secret: env_opt("GOOGLE_CLIENT_SECRET"),
            google_redirect_uri: env_opt("GOOGLE_REDIRECT_URI"),
            google_drive_enabled: parse_bool(&env_or("GOOGLE_DRIVE_ENABLED", "false")),
            google_drive_required_local: parse_bool(&env_or(
                "GOOGLE_DRIVE_REQUIRED_LOCAL",
                "false",
            )),
            frontend_dist_dir: env_or("FRONTEND_DIST_DIR", "frontend/dist"),
            storage_dir: env_or("STORAGE_DIR", "storage/app"),
            web_push_public_key: env_opt("VAPID_PUBLIC_KEY"),
            web_push_private_key: env_opt("VAPID_PRIVATE_KEY"),
        })
    }

    pub fn for_testing(database_url: String) -> Self {
        let system_domains = [
            "connect.easycheck.io.vn",
            "rust.connect.easycheck.io.vn",
            "localhost",
            "127.0.0.1",
        ]
        .into_iter()
        .map(String::from)
        .collect();

        Self {
            app_name: "EasyConnect".to_string(),
            app_env: "testing".to_string(),
            host: "127.0.0.1".to_string(),
            port: 8091,
            app_url: "http://127.0.0.1:8091".to_string(),
            timezone: "Asia/Ho_Chi_Minh".to_string(),
            database_url,
            database_max_connections: 5,
            database_acquire_timeout_secs: 5,
            session_secret: "test-session-secret-64-chars-0123456789abcdef0123456789abcdef"
                .to_string(),
            session_cookie_name: "easyconnect_session".to_string(),
            session_lifetime_minutes: 120,
            session_cookie_secure: false,
            token_encryption_key: None,
            legacy_laravel_app_key: None,
            system_domains,
            google_client_id: None,
            google_client_secret: None,
            google_redirect_uri: None,
            google_drive_enabled: false,
            google_drive_required_local: false,
            frontend_dist_dir: "frontend/dist".to_string(),
            storage_dir: "storage/app".to_string(),
            web_push_public_key: None,
            web_push_private_key: None,
        }
    }

    pub fn is_production(&self) -> bool {
        self.app_env.eq_ignore_ascii_case("production")
    }

    pub fn is_system_domain(&self, host: &str) -> bool {
        let normalized = host
            .split(':')
            .next()
            .unwrap_or(host)
            .trim()
            .to_ascii_lowercase();
        self.system_domains.contains(&normalized)
    }
}

fn env_or(key: &str, default: &str) -> String {
    std::env::var(key)
        .ok()
        .filter(|v| !v.trim().is_empty())
        .unwrap_or_else(|| default.to_string())
}

fn env_opt(key: &str) -> Option<String> {
    std::env::var(key).ok().filter(|v| !v.trim().is_empty())
}

fn parse_bool(val: &str) -> bool {
    matches!(
        val.trim().to_ascii_lowercase().as_str(),
        "1" | "true" | "yes" | "on"
    )
}

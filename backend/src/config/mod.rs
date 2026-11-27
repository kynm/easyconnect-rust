use crate::integrations::email::SmtpMail;
use crate::modules::billing::vietqr::BankTransfer;
use anyhow::{Context, Result};
use std::collections::HashSet;

#[derive(Clone)]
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
    pub drive_system: DriveSystemConfig,
    pub google_drive_teacher_client_id: Option<String>,
    pub google_drive_teacher_client_secret: Option<String>,
    pub google_drive_teacher_redirect_uri: Option<String>,
    pub frontend_dist_dir: String,
    pub storage_dir: String,
    pub web_push_public_key: Option<String>,
    pub web_push_private_key: Option<String>,
    pub web_push_enabled: bool,
    pub web_push_subject: Option<String>,
    pub smtp_mail: Option<SmtpMail>,
    pub upload_clamav_addr: Option<String>,
    pub vietqr: Option<BankTransfer>,
    pub gateway_shared_secret: Option<String>,
}

#[derive(Clone, Default)]
pub struct DriveSystemConfig {
    pub mode: Option<String>,
    pub client_id: Option<String>,
    pub client_secret: Option<String>,
    pub refresh_token: Option<String>,
    pub service_account_json: Option<String>,
    pub service_account_key_path: Option<String>,
    pub root_folder_id: Option<String>,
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
            "connect.easycheck.io.vn,connectrust.easycheck.io.vn,rust.connect.easycheck.io.vn,localhost,127.0.0.1",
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
            drive_system: DriveSystemConfig {
                mode: env_opt("GOOGLE_DRIVE_MODE"),
                client_id: env_opt("GOOGLE_DRIVE_CLIENT_ID")
                    .or_else(|| env_opt("GOOGLE_CLIENT_ID")),
                client_secret: env_opt("GOOGLE_DRIVE_CLIENT_SECRET")
                    .or_else(|| env_opt("GOOGLE_CLIENT_SECRET")),
                refresh_token: env_opt("GOOGLE_DRIVE_REFRESH_TOKEN"),
                service_account_json: env_opt("GOOGLE_DRIVE_SERVICE_ACCOUNT_JSON"),
                service_account_key_path: env_opt("GOOGLE_DRIVE_SERVICE_ACCOUNT_KEY_PATH"),
                root_folder_id: env_opt("GOOGLE_DRIVE_ROOT_FOLDER_ID"),
            },
            google_drive_required_local: parse_bool(&env_or(
                "GOOGLE_DRIVE_REQUIRED_LOCAL",
                "false",
            )),
            google_drive_teacher_client_id: env_opt("GOOGLE_DRIVE_TEACHER_CLIENT_ID"),
            google_drive_teacher_client_secret: env_opt("GOOGLE_DRIVE_TEACHER_CLIENT_SECRET"),
            google_drive_teacher_redirect_uri: env_opt("GOOGLE_DRIVE_TEACHER_REDIRECT_URI"),
            frontend_dist_dir: env_or("FRONTEND_DIST_DIR", "frontend/dist"),
            storage_dir: env_or("STORAGE_DIR", "storage/app"),
            web_push_public_key: env_opt("VAPID_PUBLIC_KEY"),
            web_push_private_key: env_opt("VAPID_PRIVATE_KEY"),
            web_push_enabled: parse_bool(&env_or("WEBPUSH_ENABLED", "false")),
            web_push_subject: env_opt("VAPID_SUBJECT"),
            smtp_mail: env_opt("SMTP_URL")
                .map(|url| {
                    let sender = env_opt("SMTP_FROM")
                        .context("SMTP_FROM là bắt buộc khi cấu hình SMTP_URL")?;
                    SmtpMail::new(&url, &sender)
                })
                .transpose()?,
            upload_clamav_addr: env_opt("UPLOAD_CLAMAV_ADDR"),
            vietqr: match (
                env_opt("VIETQR_BANK_ID"),
                env_opt("VIETQR_ACCOUNT_NO"),
                env_opt("VIETQR_ACCOUNT_NAME"),
            ) {
                (None, None, None) => None,
                (Some(bank), Some(number), Some(holder)) => {
                    let bank_name = env_opt("VIETQR_BANK_NAME").unwrap_or_else(|| bank.clone());
                    Some(BankTransfer::new(
                        bank,
                        bank_name,
                        number,
                        holder,
                        env_or("VIETQR_TEMPLATE", "compact2"),
                    )?)
                }
                _ => anyhow::bail!(
                    "VietQR yêu cầu đồng thời VIETQR_BANK_ID, VIETQR_ACCOUNT_NO và VIETQR_ACCOUNT_NAME"
                ),
            },
            gateway_shared_secret: env_opt("GATEWAY_SHARED_SECRET"),
        })
    }

    pub fn for_testing(database_url: String) -> Self {
        let system_domains = [
            "connect.easycheck.io.vn",
            "connectrust.easycheck.io.vn",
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
            drive_system: DriveSystemConfig::default(),
            google_drive_required_local: false,
            google_drive_teacher_client_id: None,
            google_drive_teacher_client_secret: None,
            google_drive_teacher_redirect_uri: None,
            frontend_dist_dir: "frontend/dist".to_string(),
            storage_dir: "storage/app".to_string(),
            web_push_public_key: None,
            web_push_private_key: None,
            web_push_enabled: false,
            web_push_subject: None,
            smtp_mail: None,
            upload_clamav_addr: None,
            vietqr: None,
            gateway_shared_secret: None,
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

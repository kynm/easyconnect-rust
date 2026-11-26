use crate::config::AppConfig;
use anyhow::{Context, Result};
use sqlx::MySqlPool;
use sqlx::mysql::{MySqlConnectOptions, MySqlPoolOptions};
use std::str::FromStr;
use std::time::Duration;

pub async fn create_pool(config: &AppConfig) -> Result<MySqlPool> {
    let options = MySqlConnectOptions::from_str(&config.database_url)
        .context("invalid DATABASE_URL")?
        .charset("utf8mb4")
        .collation("utf8mb4_unicode_ci");

    let pool = MySqlPoolOptions::new()
        .max_connections(config.database_max_connections)
        .acquire_timeout(Duration::from_secs(config.database_acquire_timeout_secs))
        .idle_timeout(Duration::from_secs(300))
        .test_before_acquire(true)
        .connect_with(options)
        .await
        .context("failed to connect to MySQL database")?;

    Ok(pool)
}

pub async fn ping(pool: &MySqlPool) -> Result<(), sqlx::Error> {
    sqlx::query_scalar::<_, i32>("SELECT 1")
        .fetch_one(pool)
        .await?;
    Ok(())
}

pub async fn run_migrations(pool: &MySqlPool) -> Result<()> {
    sqlx::migrate!("./migrations")
        .run(pool)
        .await
        .context("failed to apply SQLx migrations")?;
    Ok(())
}

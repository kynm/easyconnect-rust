use anyhow::Result;
use easyconnect_server::app::{AppState, build_router};
use easyconnect_server::config::AppConfig;
use easyconnect_server::database;
use easyconnect_server::jobs::spawn_quiz_expiry_worker;
use easyconnect_server::jobs::tokio_util_shutdown::ShutdownToken;
use easyconnect_server::modules::notifications::web_push;
use easyconnect_server::shared::AppMetrics;
use std::net::SocketAddr;
use std::sync::Arc;
use tokio::net::TcpListener;
use tracing_subscriber::EnvFilter;

#[tokio::main]
async fn main() -> Result<()> {
    let config = Arc::new(AppConfig::from_env()?);

    let filter = EnvFilter::try_from_default_env()
        .unwrap_or_else(|_| EnvFilter::new("info,easyconnect_server=debug"));
    tracing_subscriber::fmt()
        .with_env_filter(filter)
        .json()
        .init();

    let db = database::create_pool(&config).await?;
    database::run_migrations(&db).await?;

    let (shutdown_tx, shutdown_token) = ShutdownToken::new();
    spawn_quiz_expiry_worker(db.clone(), shutdown_token.clone());
    web_push::spawn_worker(db.clone(), Arc::clone(&config), shutdown_token);

    let state = AppState {
        config: Arc::clone(&config),
        db,
        metrics: Arc::new(AppMetrics::default()),
    };

    let app = build_router(state);
    let addr: SocketAddr = format!("{}:{}", config.host, config.port).parse()?;
    tracing::info!(%addr, env = %config.app_env, "starting EasyConnect Rust server");

    let listener = TcpListener::bind(addr).await?;
    axum::serve(listener, app)
        .with_graceful_shutdown(async move {
            let _ = tokio::signal::ctrl_c().await;
            tracing::info!("shutdown signal received");
            let _ = shutdown_tx.send(true);
        })
        .await?;

    Ok(())
}

use crate::modules::examinations::finalize_attempt_in_tx;
use sqlx::MySqlPool;
use std::time::Duration;
use tokio_util_shutdown::ShutdownToken;

/// Simple cancellation wrapper using `tokio::sync::watch` (zero extra crate needed).
pub mod tokio_util_shutdown {
    use tokio::sync::watch;

    #[derive(Clone)]
    pub struct ShutdownToken(pub watch::Receiver<bool>);

    impl ShutdownToken {
        pub fn new() -> (watch::Sender<bool>, Self) {
            let (tx, rx) = watch::channel(false);
            (tx, Self(rx))
        }
    }
}

/// Background Tokio worker replacing Laravel `quizzes:expire` schedule (every 60s).
/// Uses MySQL `GET_LOCK` to prevent overlapping runs across instances.
pub fn spawn_quiz_expiry_worker(pool: MySqlPool, mut shutdown: ShutdownToken) {
    tokio::spawn(async move {
        let mut interval = tokio::time::interval(Duration::from_secs(60));
        loop {
            tokio::select! {
                _ = interval.tick() => {
                    if let Err(err) = expire_overdue_attempts(&pool).await {
                        tracing::error!(error = %err, "quiz expiry worker cycle failed");
                    }
                }
                _ = shutdown.0.changed() => {
                    tracing::info!("quiz expiry worker shutting down gracefully");
                    break;
                }
            }
        }
    });
}

async fn expire_overdue_attempts(pool: &MySqlPool) -> anyhow::Result<()> {
    let lock_acquired: Option<i32> =
        sqlx::query_scalar("SELECT GET_LOCK('easyconnect_rust_quizzes_expire', 0)")
            .fetch_one(pool)
            .await?;
    if lock_acquired != Some(1) {
        return Ok(());
    }

    let ids: Vec<u64> = sqlx::query_scalar(
        "SELECT id FROM quiz_attempts WHERE status = 'IN_PROGRESS' AND expires_at <= UTC_TIMESTAMP() LIMIT 100",
    )
    .fetch_all(pool)
    .await?;

    for id in ids {
        let mut tx = pool.begin().await?;
        let still_open: Option<String> =
            sqlx::query_scalar("SELECT status FROM quiz_attempts WHERE id = ? FOR UPDATE")
                .bind(id)
                .fetch_optional(&mut *tx)
                .await?;

        if matches!(still_open.as_deref(), Some("IN_PROGRESS")) {
            let _ = finalize_attempt_in_tx(&mut tx, id, true).await?;
        }
        tx.commit().await?;
    }

    let _ = sqlx::query("SELECT RELEASE_LOCK('easyconnect_rust_quizzes_expire')")
        .execute(pool)
        .await;
    Ok(())
}

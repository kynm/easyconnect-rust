use crate::config::AppConfig;
use crate::jobs::tokio_util_shutdown::ShutdownToken;
use crate::shared::new_public_id;
use base64::{Engine, engine::general_purpose::URL_SAFE_NO_PAD};
use sad_web_push::{
    ContentEncoding, SubscriptionInfo, VapidSignatureBuilder, WebPushMessageBuilder,
};
use sqlx::{FromRow, MySql, MySqlPool, Transaction};
use std::sync::Arc;
use std::time::Duration;

const QUEUE: &str = "web_push";

pub(crate) fn configuration(config: &AppConfig) -> Option<(&str, &str, &str)> {
    if !config.web_push_enabled {
        return None;
    }
    let public = config.web_push_public_key.as_deref()?;
    let private = config.web_push_private_key.as_deref()?;
    let subject = config.web_push_subject.as_deref()?;
    let contact = reqwest::Url::parse(subject).ok()?;
    let valid_contact = match contact.scheme() {
        "mailto" => contact.path().contains('@') && contact.query().is_none(),
        "https" => {
            contact.host_str().is_some()
                && contact.username().is_empty()
                && contact.password().is_none()
        }
        _ => false,
    };
    let signing_key = VapidSignatureBuilder::from_base64_no_sub(private).ok()?;
    (valid_contact && URL_SAFE_NO_PAD.encode(signing_key.get_public_key()) == public)
        .then_some((public, private, subject))
}

pub(super) fn valid_endpoint(raw: &str) -> bool {
    if raw.len() > 2048 {
        return false;
    }
    reqwest::Url::parse(raw).is_ok_and(|url| {
        if url.scheme() != "https"
            || url.port().is_some()
            || !url.username().is_empty()
            || url.password().is_some()
            || url.fragment().is_some()
        {
            return false;
        }
        match url.host_str() {
            Some("fcm.googleapis.com") => url.path().starts_with("/fcm/send/"),
            Some("updates.push.services.mozilla.com") => url.path().starts_with("/wpush/"),
            Some("web.push.apple.com") => url.path().starts_with('/'),
            Some(host) if host.ends_with(".notify.windows.com") => url.path().starts_with('/'),
            _ => false,
        }
    })
}

pub(super) fn canonical_key(raw: &str, len: usize) -> Option<String> {
    let normalized = raw.trim().trim_end_matches('=');
    if normalized.len() > 90 {
        return None;
    }
    let bytes = URL_SAFE_NO_PAD.decode(normalized).ok()?;
    (bytes.len() == len && (len != 65 || bytes.first() == Some(&4)))
        .then(|| URL_SAFE_NO_PAD.encode(bytes))
}

pub(crate) async fn enqueue(
    tx: &mut Transaction<'_, MySql>,
    notification: u64,
) -> sqlx::Result<()> {
    sqlx::query(
        "INSERT INTO ec_background_jobs (job_key, queue, job_type, payload, max_attempts)
         SELECT CONCAT('web_push:', nr.id, ':', p.id), 'web_push', 'SEND_NOTIFICATION',
                JSON_OBJECT('recipient', nr.id, 'subscription', p.id), 5
         FROM notification_recipients nr JOIN push_subscriptions p ON p.user_id = nr.user_id
         WHERE nr.notification_id = ?
         ON DUPLICATE KEY UPDATE job_key = job_key",
    )
    .bind(notification)
    .execute(&mut **tx)
    .await?;
    Ok(())
}

pub fn spawn_worker(pool: MySqlPool, config: Arc<AppConfig>, mut shutdown: ShutdownToken) {
    if configuration(&config).is_none() {
        if config.web_push_enabled {
            tracing::warn!("Web Push is enabled without a valid VAPID key pair or subject");
        }
        return;
    }
    let client = match reqwest::Client::builder()
        .timeout(Duration::from_secs(8))
        .redirect(reqwest::redirect::Policy::none())
        .build()
    {
        Ok(client) => client,
        Err(_) => {
            tracing::warn!("Unable to start Web Push HTTP client");
            return;
        }
    };
    tokio::spawn(async move {
        let mut timer = tokio::time::interval(Duration::from_secs(5));
        timer.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Skip);
        loop {
            tokio::select! {
                _ = shutdown.0.changed() => break,
                _ = timer.tick() => {
                    for _ in 0..10 {
                        if *shutdown.0.borrow() { break; }
                        match deliver_one(&pool, &config, &client).await {
                            Ok(true) => (),
                            Ok(false) => break,
                            Err(_) => {
                                tracing::warn!("Web Push delivery queue cycle failed");
                                break;
                            },
                        }
                    }
                }
            }
        }
    });
}

#[derive(FromRow)]
struct ClaimedJob {
    id: u64,
    attempts: u16,
    max_attempts: u16,
}

#[derive(FromRow)]
struct Target {
    subscription_id: u64,
    user_id: u64,
    recipient_public_id: String,
    endpoint: String,
    public_key: String,
    auth_token: String,
    content_encoding: String,
}

async fn deliver_one(
    pool: &MySqlPool,
    config: &AppConfig,
    client: &reqwest::Client,
) -> sqlx::Result<bool> {
    let Some((_, private, subject)) = configuration(config) else {
        return Ok(false);
    };
    let mut tx = pool.begin().await?;
    sqlx::query(
        "UPDATE ec_background_jobs SET status = 'FAILED', completed_at = NOW(), locked_at = NULL, locked_by = NULL,
                 last_error = 'expired'
         WHERE queue = ? AND status = 'RUNNING' AND locked_at < NOW() - INTERVAL 60 SECOND
            AND (attempts >= max_attempts OR created_at < NOW() - INTERVAL 1 DAY)",
    ).bind(QUEUE).execute(&mut *tx).await?;
    let Some(job) = sqlx::query_as::<_, ClaimedJob>(
        "SELECT id, attempts, max_attempts FROM ec_background_jobs
         WHERE queue = ? AND job_type = 'SEND_NOTIFICATION' AND
            ((status = 'PENDING' AND available_at <= NOW()) OR (status = 'RUNNING' AND locked_at < NOW() - INTERVAL 60 SECOND))
         ORDER BY available_at, id LIMIT 1 FOR UPDATE SKIP LOCKED",
    ).bind(QUEUE).fetch_optional(&mut *tx).await? else {
        tx.commit().await?;
        return Ok(false);
    };
    let claim = new_public_id();
    sqlx::query(
        "UPDATE ec_background_jobs SET status = 'RUNNING', attempts = attempts + 1, locked_at = NOW(), locked_by = ? WHERE id = ?",
    ).bind(&claim).bind(job.id).execute(&mut *tx).await?;
    tx.commit().await?;

    let target = sqlx::query_as::<_, Target>(
        "SELECT p.id AS subscription_id, p.user_id, nr.public_id AS recipient_public_id, p.endpoint,
                p.public_key, p.auth_token, p.content_encoding
         FROM ec_background_jobs j
         JOIN notification_recipients nr ON nr.id = CAST(j.payload->>'$.recipient' AS UNSIGNED)
         JOIN notifications n ON n.id = nr.notification_id AND n.status = 'SENT'
         JOIN users u ON u.id = nr.user_id AND u.status = 'ACTIVE'
         JOIN push_subscriptions p ON p.id = CAST(j.payload->>'$.subscription' AS UNSIGNED) AND p.user_id = nr.user_id
         WHERE j.id = ? AND j.locked_by = ? AND nr.read_at IS NULL AND j.created_at >= NOW() - INTERVAL 1 DAY",
    ).bind(job.id).bind(&claim).fetch_optional(pool).await?;
    let outcome = match target {
        Some(target) => {
            let outcome = send(client, private, subject, &target).await;
            if matches!(outcome, Delivery::Gone) {
                sqlx::query(
                    "DELETE FROM push_subscriptions WHERE id = ? AND user_id = ? AND BINARY endpoint = BINARY ?
                       AND BINARY public_key = BINARY ? AND BINARY auth_token = BINARY ?",
                ).bind(target.subscription_id).bind(target.user_id).bind(&target.endpoint)
                    .bind(&target.public_key).bind(&target.auth_token).execute(pool).await?;
            }
            outcome
        }
        None => Delivery::Skipped,
    };
    let attempts = job.attempts.saturating_add(1);
    let (status, error) = match outcome {
        Delivery::Sent | Delivery::Skipped | Delivery::Gone => ("COMPLETED", None),
        Delivery::Retry if attempts < job.max_attempts => ("PENDING", Some("temporary_failure")),
        Delivery::Retry => ("FAILED", Some("temporary_failure")),
        Delivery::Rejected => ("FAILED", Some("invalid_subscription_or_provider_rejection")),
    };
    sqlx::query(
        "UPDATE ec_background_jobs SET status = ?, last_error = ?, locked_by = NULL, locked_at = NULL,
                 completed_at = IF(? = 'PENDING', NULL, NOW()), available_at = DATE_ADD(NOW(), INTERVAL ? SECOND)
         WHERE id = ? AND locked_by = ?",
    ).bind(status).bind(error).bind(status).bind(15u32 << attempts.min(5)).bind(job.id).bind(claim)
        .execute(pool).await?;
    Ok(true)
}

enum Delivery {
    Skipped,
    Sent,
    Gone,
    Retry,
    Rejected,
}

fn push_message(
    private: &str,
    subject: &str,
    target: &Target,
) -> Option<sad_web_push::WebPushMessage> {
    if !valid_endpoint(&target.endpoint) {
        return None;
    }
    let subscription = SubscriptionInfo::new(
        target.endpoint.trim(),
        canonical_key(&target.public_key, 65)?.as_str(),
        canonical_key(&target.auth_token, 16)?.as_str(),
    );
    let mut vapid = VapidSignatureBuilder::from_base64(private, &subscription).ok()?;
    vapid.add_claim("sub", subject);
    let payload = serde_json::json!({"tag":target.recipient_public_id});
    let payload = payload.to_string();
    let mut message = WebPushMessageBuilder::new(&subscription);
    let encoding = match target.content_encoding.as_str() {
        "aes128gcm" => ContentEncoding::Aes128Gcm,
        "aesgcm" => ContentEncoding::AesGcm,
        _ => return None,
    };
    message.set_ttl(86_400);
    message.set_topic(target.recipient_public_id.clone());
    message.set_payload(encoding, payload.as_bytes());
    message.set_vapid_signature(vapid.build().ok()?);
    message.build().ok()
}

async fn send(client: &reqwest::Client, private: &str, subject: &str, target: &Target) -> Delivery {
    let Some(message) = push_message(private, subject, target) else {
        return Delivery::Rejected;
    };
    let Some(payload) = message.payload else {
        return Delivery::Rejected;
    };
    let mut request = client
        .post(message.endpoint.to_string())
        .header("TTL", message.ttl.to_string())
        .header("Content-Encoding", &target.content_encoding)
        .header("Content-Type", "application/octet-stream");
    if let Some(topic) = message.topic {
        request = request.header("Topic", topic);
    }
    for (name, value) in payload.crypto_headers {
        let Ok(mut value) = reqwest::header::HeaderValue::from_str(&value) else {
            return Delivery::Rejected;
        };
        if name.eq_ignore_ascii_case("authorization") {
            value.set_sensitive(true);
        }
        request = request.header(name, value);
    }
    match request.body(payload.content).send().await {
        Ok(response) => match response.status().as_u16() {
            200..=299 => Delivery::Sent,
            404 | 410 => Delivery::Gone,
            429 | 500..=599 => Delivery::Retry,
            _ => Delivery::Rejected,
        },
        Err(_) => Delivery::Retry,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_known_push_providers_are_accepted() {
        assert!(valid_endpoint("https://fcm.googleapis.com/fcm/send/test"));
        assert!(valid_endpoint(
            "https://updates.push.services.mozilla.com/wpush/v2/test"
        ));
        assert!(!valid_endpoint(
            "https://fcm.googleapis.com.example.net/fcm/send/test"
        ));
        assert!(!valid_endpoint(
            "https://user@fcm.googleapis.com/fcm/send/test"
        ));
        assert!(!valid_endpoint(
            "https://fcm.googleapis.com:444/fcm/send/test"
        ));
    }

    #[test]
    fn push_payload_has_encryption_and_vapid_authorization() -> anyhow::Result<()> {
        let private = URL_SAFE_NO_PAD.encode([3; 32]);
        let receiver = VapidSignatureBuilder::from_base64_no_sub(&URL_SAFE_NO_PAD.encode([19; 32]))
            .map_err(|_| anyhow::anyhow!("invalid synthetic key"))?;
        let target = Target {
            subscription_id: 1,
            user_id: 1,
            recipient_public_id: new_public_id(),
            endpoint: "https://fcm.googleapis.com/fcm/send/staging-example".into(),
            public_key: URL_SAFE_NO_PAD.encode(receiver.get_public_key()),
            auth_token: URL_SAFE_NO_PAD.encode([7; 16]),
            content_encoding: "aes128gcm".into(),
        };
        let message = push_message(&private, "mailto:staging@example.invalid", &target)
            .ok_or_else(|| anyhow::anyhow!("could not build push payload"))?;
        assert_eq!(
            message.topic.as_deref(),
            Some(target.recipient_public_id.as_str())
        );
        let payload = message
            .payload
            .ok_or_else(|| anyhow::anyhow!("missing push payload"))?;
        assert_ne!(payload.content, target.recipient_public_id.as_bytes());
        assert!(payload.crypto_headers.iter().any(|(name, value)| {
            name.eq_ignore_ascii_case("authorization") && value.starts_with("vapid t=")
        }));
        Ok(())
    }
}

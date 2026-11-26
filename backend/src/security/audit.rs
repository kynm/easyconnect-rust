use serde_json::{Map, Value};
use sqlx::MySqlPool;

const SENSITIVE_KEYS: &[&str] = &[
    "password",
    "current_password",
    "password_confirmation",
    "token",
    "access_token",
    "refresh_token",
    "remember_token",
    "secret",
    "recovery_code",
    "recovery_code_hash",
    "authorization",
    "cookie",
];

/// Recursively redact sensitive fields before logging or persisting to `audit_logs`.
pub fn sanitize_payload(value: Value) -> Value {
    match value {
        Value::Object(map) => {
            let mut clean = Map::with_capacity(map.len());
            for (k, v) in map {
                let lower = k.to_ascii_lowercase();
                if SENSITIVE_KEYS.iter().any(|s| lower.contains(s)) {
                    clean.insert(k, Value::String("[REDACTED]".to_string()));
                } else {
                    clean.insert(k, sanitize_payload(v));
                }
            }
            Value::Object(clean)
        }
        Value::Array(items) => Value::Array(items.into_iter().map(sanitize_payload).collect()),
        other => other,
    }
}

#[allow(clippy::too_many_arguments)]
pub async fn record_audit(
    pool: &MySqlPool,
    actor_user_id: Option<u64>,
    action: &str,
    entity_type: Option<&str>,
    entity_id: Option<u64>,
    payload: Value,
    ip_address: Option<&str>,
    user_agent: Option<&str>,
) {
    let sanitized = sanitize_payload(payload);
    let res = sqlx::query(
        "INSERT INTO audit_logs (user_id, action, auditable_type, auditable_id, payload, ip_address, user_agent, created_at)
         VALUES (?, ?, ?, ?, ?, ?, ?, NOW())",
    )
    .bind(actor_user_id)
    .bind(action)
    .bind(entity_type)
    .bind(entity_id)
    .bind(sqlx::types::Json(sanitized))
    .bind(ip_address)
    .bind(user_agent)
    .execute(pool)
    .await;

    if let Err(err) = res {
        tracing::warn!(action = action, error = %err, "failed to persist audit log");
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn redacts_nested_secrets() {
        let raw = json!({
            "username": "teacher1",
            "password": "secret",
            "nested": {
                "refresh_token": "1//abc",
                "safe": 42
            }
        });
        let clean = sanitize_payload(raw);
        assert_eq!(clean["username"], "teacher1");
        assert_eq!(clean["password"], "[REDACTED]");
        assert_eq!(clean["nested"]["refresh_token"], "[REDACTED]");
        assert_eq!(clean["nested"]["safe"], 42);
    }
}

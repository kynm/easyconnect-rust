use aes::Aes256;
use aes_gcm::aead::{Aead, KeyInit, OsRng};
use aes_gcm::{Aes256Gcm, Nonce};
use anyhow::{Context, Result, anyhow};
use base64::Engine;
use base64::engine::general_purpose::STANDARD as B64;
use cbc::cipher::{BlockDecryptMut, KeyIvInit, block_padding::Pkcs7};
use hmac::{Hmac, Mac};
use rand::RngCore;
use serde::Deserialize;
use sha2::Sha256;
use subtle::ConstantTimeEq;

type Aes256CbcDec = cbc::Decryptor<Aes256>;
type HmacSha256 = Hmac<Sha256>;

const GCM_PREFIX: &str = "ec_gcm_v1:";

/// Encrypt sensitive token (e.g. Google Drive refresh token or invitation raw token) using AES-256-GCM.
pub fn encrypt_gcm(plaintext: &str, key_b64: &str) -> Result<String> {
    let key_bytes = decode_key_32(key_b64)?;
    let cipher = Aes256Gcm::new_from_slice(&key_bytes)
        .map_err(|e| anyhow!("invalid AES-256-GCM key: {e}"))?;

    let mut nonce_bytes = [0u8; 12];
    OsRng.fill_bytes(&mut nonce_bytes);
    let nonce = Nonce::from_slice(&nonce_bytes);

    let ciphertext = cipher
        .encrypt(nonce, plaintext.as_bytes())
        .map_err(|e| anyhow!("AES-256-GCM encryption failed: {e}"))?;

    let mut combined = Vec::with_capacity(12 + ciphertext.len());
    combined.extend_from_slice(&nonce_bytes);
    combined.extend_from_slice(&ciphertext);

    Ok(format!("{GCM_PREFIX}{}", B64.encode(combined)))
}

/// Decrypt AES-256-GCM payload created by `encrypt_gcm`.
pub fn decrypt_gcm(payload: &str, key_b64: &str) -> Result<String> {
    let encoded = payload
        .strip_prefix(GCM_PREFIX)
        .ok_or_else(|| anyhow!("payload missing ec_gcm_v1 prefix"))?;
    let raw = B64
        .decode(encoded)
        .context("invalid base64 in gcm payload")?;
    if raw.len() < 13 {
        return Err(anyhow!("gcm payload too short"));
    }
    let key_bytes = decode_key_32(key_b64)?;
    let cipher = Aes256Gcm::new_from_slice(&key_bytes)
        .map_err(|e| anyhow!("invalid AES-256-GCM key: {e}"))?;

    let nonce = Nonce::from_slice(&raw[..12]);
    let plaintext = cipher
        .decrypt(nonce, &raw[12..])
        .map_err(|_| anyhow!("AES-256-GCM decryption failed"))?;

    String::from_utf8(plaintext).context("decrypted token is not valid UTF-8")
}

#[derive(Deserialize)]
struct LaravelCryptPayload {
    iv: String,
    value: String,
    mac: String,
}

/// Read-only compatibility decryptor for Laravel `Crypt::encryptString` / `Crypt::encrypt`
/// (AES-256-CBC + HMAC-SHA256 using `APP_KEY` with optional `base64:` prefix).
pub fn decrypt_laravel_crypt(payload_b64: &str, laravel_app_key: &str) -> Result<String> {
    let key_b64 = laravel_app_key
        .strip_prefix("base64:")
        .unwrap_or(laravel_app_key);
    let key_bytes = decode_key_32(key_b64)?;

    let json_bytes = B64
        .decode(payload_b64.trim())
        .context("invalid base64 in Laravel Crypt payload")?;
    let parsed: LaravelCryptPayload =
        serde_json::from_slice(&json_bytes).context("invalid JSON in Laravel Crypt payload")?;

    // Verify HMAC-SHA256(iv || value, key) in constant time
    let mut mac =
        <HmacSha256 as Mac>::new_from_slice(&key_bytes).map_err(|_| anyhow!("invalid hmac key"))?;
    mac.update(parsed.iv.as_bytes());
    mac.update(parsed.value.as_bytes());
    let expected_mac_hex = hex::encode(mac.finalize().into_bytes());
    if expected_mac_hex
        .as_bytes()
        .ct_eq(parsed.mac.as_bytes())
        .unwrap_u8()
        != 1
    {
        return Err(anyhow!("Laravel Crypt MAC verification failed"));
    }

    let iv = B64.decode(&parsed.iv).context("invalid IV base64")?;
    let mut ciphertext = B64
        .decode(&parsed.value)
        .context("invalid ciphertext base64")?;
    if iv.len() != 16 {
        return Err(anyhow!("invalid AES-CBC IV length"));
    }

    let decrypted = Aes256CbcDec::new_from_slices(&key_bytes, &iv)
        .map_err(|_| anyhow!("invalid AES-256-CBC key/iv"))?
        .decrypt_padded_mut::<Pkcs7>(&mut ciphertext)
        .map_err(|_| anyhow!("AES-256-CBC PKCS7 unpad failed"))?;

    let text = String::from_utf8(decrypted.to_vec()).context("decrypted bytes not UTF-8")?;

    // If Laravel used PHP serialize (`s:LEN:"...";`), unwrap safely without executing anything
    if let Some(unwrapped) = unwrap_php_serialized_string(&text) {
        return Ok(unwrapped);
    }
    Ok(text)
}

/// Decrypt either Rust AES-256-GCM or legacy Laravel Crypt payload.
/// Returns `(plaintext, needs_reencrypt)`.
pub fn decrypt_token_compat(
    stored: &str,
    gcm_key: Option<&str>,
    legacy_laravel_key: Option<&str>,
) -> Result<(String, bool)> {
    if stored.starts_with(GCM_PREFIX) {
        let key = gcm_key.ok_or_else(|| anyhow!("TOKEN_ENCRYPTION_KEY is not configured"))?;
        return Ok((decrypt_gcm(stored, key)?, false));
    }
    if let Some(legacy_key) = legacy_laravel_key {
        let plain = decrypt_laravel_crypt(stored, legacy_key)?;
        return Ok((plain, true));
    }
    Err(anyhow!(
        "unable to decrypt legacy token without LEGACY_LARAVEL_APP_KEY"
    ))
}

fn decode_key_32(key_b64: &str) -> Result<[u8; 32]> {
    let bytes = B64.decode(key_b64.trim()).context("invalid base64 key")?;
    if bytes.len() != 32 {
        return Err(anyhow!("expected 32-byte key, got {} bytes", bytes.len()));
    }
    let mut out = [0u8; 32];
    out.copy_from_slice(&bytes);
    Ok(out)
}

fn unwrap_php_serialized_string(input: &str) -> Option<String> {
    let rest = input.strip_prefix("s:")?;
    let (len_str, after_colon) = rest.split_once(':')?;
    let expected_len: usize = len_str.parse().ok()?;
    let inner = after_colon.strip_prefix('"')?.strip_suffix("\";")?;
    if inner.len() == expected_len {
        Some(inner.to_string())
    } else {
        None
    }
}

#[cfg(test)]
#[allow(clippy::expect_used, clippy::unwrap_used)]
mod tests {
    use super::*;
    use cbc::cipher::BlockEncryptMut;

    #[test]
    fn gcm_encrypt_decrypt_roundtrip() {
        let key = B64.encode([7u8; 32]);
        let enc = encrypt_gcm("1//refresh-token-secret", &key).expect("encrypt");
        assert!(enc.starts_with(GCM_PREFIX));
        let (dec, needs_reenc) = decrypt_token_compat(&enc, Some(&key), None).expect("decrypt");
        assert_eq!(dec, "1//refresh-token-secret");
        assert!(!needs_reenc);
    }

    #[test]
    fn laravel_crypt_compat_roundtrip() {
        let key_bytes = [42u8; 32];
        let key_str = format!("base64:{}", B64.encode(key_bytes));
        let iv_bytes = [9u8; 16];
        let iv_b64 = B64.encode(iv_bytes);

        let plaintext = r#"s:12:"drive-secret";"#;
        type Aes256CbcEnc = cbc::Encryptor<Aes256>;
        let ct = Aes256CbcEnc::new_from_slices(&key_bytes, &iv_bytes)
            .expect("enc")
            .encrypt_padded_vec_mut::<Pkcs7>(plaintext.as_bytes());
        let val_b64 = B64.encode(ct);

        let mut mac = <HmacSha256 as Mac>::new_from_slice(&key_bytes).expect("hmac");
        mac.update(iv_b64.as_bytes());
        mac.update(val_b64.as_bytes());
        let mac_hex = hex::encode(mac.finalize().into_bytes());

        let json = serde_json::json!({ "iv": iv_b64, "value": val_b64, "mac": mac_hex });
        let payload_b64 = B64.encode(json.to_string().as_bytes());

        let (dec, needs_reenc) =
            decrypt_token_compat(&payload_b64, None, Some(&key_str)).expect("compat decrypt");
        assert_eq!(dec, "drive-secret");
        assert!(needs_reenc);
    }
}

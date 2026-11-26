use anyhow::{Result, anyhow};
use argon2::Argon2;
use argon2::password_hash::rand_core::OsRng;
use argon2::password_hash::{PasswordHash, PasswordHasher, PasswordVerifier, SaltString};

/// Hash a new password using Argon2id (standard for all new/rehashed passwords).
pub fn hash_password(plain: &str) -> Result<String> {
    let salt = SaltString::generate(&mut OsRng);
    let argon2 = Argon2::default();
    let hash = argon2
        .hash_password(plain.as_bytes(), &salt)
        .map_err(|e| anyhow!("argon2 hash failed: {e}"))?
        .to_string();
    Ok(hash)
}

/// Verify a password against either Argon2id (`$argon2id$`) or legacy PHP Bcrypt (`$2y$`, `$2b$`, `$2a$`).
pub fn verify_password(plain: &str, stored_hash: &str) -> bool {
    if stored_hash.starts_with("$argon2") {
        let Ok(parsed) = PasswordHash::new(stored_hash) else {
            return false;
        };
        Argon2::default()
            .verify_password(plain.as_bytes(), &parsed)
            .is_ok()
    } else if stored_hash.starts_with("$2y$")
        || stored_hash.starts_with("$2b$")
        || stored_hash.starts_with("$2a$")
    {
        bcrypt::verify(plain, stored_hash).unwrap_or(false)
    } else {
        false
    }
}

/// Returns true if the stored hash is legacy Bcrypt and should be transparently upgraded to Argon2id.
pub fn needs_rehash(stored_hash: &str) -> bool {
    !stored_hash.starts_with("$argon2id$")
}

#[cfg(test)]
#[allow(clippy::expect_used, clippy::unwrap_used)]
mod tests {
    use super::*;

    #[test]
    fn argon2id_roundtrip() {
        let hashed = hash_password("EasyConnect@2026").expect("hash");
        assert!(hashed.starts_with("$argon2id$"));
        assert!(verify_password("EasyConnect@2026", &hashed));
        assert!(!verify_password("wrong-password", &hashed));
        assert!(!needs_rehash(&hashed));
    }

    #[test]
    fn legacy_php_bcrypt_2y_compatible() {
        // Generate a $2y$ hash (same prefix PHP password_hash(PASSWORD_BCRYPT) emits)
        let bcrypt_2b = bcrypt::hash("LegacyPass123!", 4).expect("bcrypt hash");
        let php_2y = bcrypt_2b.replacen("$2b$", "$2y$", 1);
        assert!(php_2y.starts_with("$2y$"));
        assert!(verify_password("LegacyPass123!", &php_2y));
        assert!(!verify_password("WrongPass", &php_2y));
        assert!(needs_rehash(&php_2y));
    }
}

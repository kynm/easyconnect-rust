# EasyConnect — Production Rollback Plan

> **Rule:** Never blindly point traffic back to PHP if incompatible schema changes occurred. Because Rust migrations are strictly additive (`ec_sessions`, `ec_background_jobs`, `_sqlx_migrations`) and all 74 core tables keep identical schemas, rollback preserves data written during Rust operation — WITH TWO IMPORTANT CAVEATS:

## 1. Rollback Caveats to Account For
1. **Argon2id Rehashed Passwords:** Users who logged in on Rust had their `$2y$` Bcrypt hash upgraded to `$argon2id$`. PHP 8.3+ supports verifying `$argon2id$` natively (`password_verify()`), so PHP login continues to work seamlessly!
2. **AES-256-GCM Re-encrypted Tokens (`user_google_connections`):** If Rust re-encrypted a teacher's refresh token from Laravel `Crypt` to `ec_gcm_v1:`, PHP `Crypt::decryptString` cannot read `ec_gcm_v1:`. Mitigation: during the initial canary window, keep `TOKEN_ENCRYPTION_KEY` in read-only compat mode OR instruct affected teachers to reconnect Google Drive if rolling back to PHP.

## 2. Rollback Steps
1. For Rust-to-Rust release rollback: run `deploy/windows/rollback.ps1 -TargetReleaseDir D:\services\easyconnect\releases\<previous>`.
2. For emergency fallback to PHP:
   - Restore previous Apache VirtualHost pointing to PHP `public/`.
   - Reload Apache gracefully (`httpd -k restart`).
   - Verify PHP `/up` and `/login` return HTTP 200.
   - Preserve `ec_sessions`, `ec_background_jobs`, and Rust logs for root-cause postmortem.

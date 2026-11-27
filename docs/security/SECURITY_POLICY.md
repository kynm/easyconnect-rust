# EasyConnect Rust — Security Policy & Enforcement Matrix

> **Zero EasyCheck Legacy Coupling:** No wildcard `*.easycheck.io.vn` credentialed CORS, no shared `.easycheck.io.vn` cookie domain, no `student_connection_codes`, no `api.easycheck.io.vn` outbound traffic.

| OWASP Control | Implementation in `easyconnect-rust` |
|---|---|
| SQL Injection | 100% SQLx parameterized queries (`?` bindings), zero string interpolation |
| Password Storage | Argon2id for all new/rehashed passwords + legacy PHP Bcrypt `$2y$` verification (`spawn_blocking`) |
| Token Encryption at Rest | AES-256-GCM (`TOKEN_ENCRYPTION_KEY`) + read-only Laravel `Crypt` compat (`LEGACY_LARAVEL_APP_KEY`) |
| Session Security | Server-side `ec_sessions`, host-only `HttpOnly` + `SameSite=Lax` + `Secure` (HTTPS), rotated on login |
| CSRF | Cookie-authenticated mutations require the session token in `X-CSRF-Token`. Cookie-authenticated clients can read it via `GET /api/v1/auth/session` with `private, no-store`. Bearer-only authentication continues to use its authorization header. |
| Zero Internal ID Leakage | Compile-time ULID `public_id` DTOs; internal `u64` PKs never serialized |
| Examination Anti-Cheat | Immutable `attempt_questions` snapshot, server-authoritative `expires_at`, `SELECT ... FOR UPDATE`, `is_correct` stripped while `IN_PROGRESS` |
| Upload Security | Extension denylist (`.php`, `.svg`, `.exe`), magic-byte verification, path traversal guard, 52 MiB body limit |
| Audit Redaction | `security::audit::sanitize_payload` recursively replaces passwords/tokens/secrets with `[REDACTED]` |
| Safety & Memory | `#![forbid(unsafe_code)]` workspace-wide + `cargo clippy -- -D warnings` |
| Network Isolation | Loopback-only bind (`127.0.0.1:8091`), `/metrics` restricted to `Require local` in Apache |

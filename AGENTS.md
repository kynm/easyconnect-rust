# AGENTS.md — EasyConnect Rust Governance Rules

> **Authority:** Mandatory governance for all AI coding assistants working on `easyconnect-rust`.

1. **Read Architecture First:** Read `d:\laragon\www\easyconnect\docs\audit\*` and `docs/` before modifying any code.
2. **Preserve Business Invariants:** Never silently alter scoring, quiz snapshot immutability, server-authoritative timers, workspace isolation, or upload security rules.
3. **Zero EasyCheck Integration:** Never re-introduce `api.easycheck.io.vn`, `student_connection_codes`, `/api/v1/attendance`, `/auth/google/link`, wildcard `*.easycheck.io.vn` CORS, or shared `.easycheck.io.vn` session cookies.
4. **Zero Internal ID Leakage:** Never expose internal `u64` primary keys in API responses or routes. Always use `public_id` (ULID `char(26)`).
5. **No Secrets in Git or Logs:** Never commit `.env`, tokens, passwords, or student PII. Redact all sensitive fields in logs and `audit_logs`.
6. **Mandatory Verification:** Run `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets --locked -- -D warnings`, `cargo test --workspace --locked` after every module change.
7. **No Unapproved Production Mutations:** Never run migrations against production or switch Apache/Cloudflare production traffic without explicit human G2 approval.
8. **No `unwrap()`/`expect()` on Untrusted Input:** Use typed `AppError` everywhere in HTTP handlers and services.

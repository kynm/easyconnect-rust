# EasyConnect — Database Migration Plan (PHP → Rust MySQL 8)

> **Database Engine:** MySQL 8 (`utf8mb4_unicode_ci`) | **Strategy:** In-place schema preservation + additive Rust tables (`ec_sessions`, `ec_background_jobs`, `_sqlx_migrations`)

## 1. Zero-Rewrite Core Schema
- All **74 core EasyConnect business tables** remain intact with identical primary keys, foreign keys, ULIDs (`public_id`), timestamps, and `DECIMAL` precision.
- `student_connection_codes` (EasyCheck legacy) is **retained untouched** during staging and cutover; never queried by Rust. Cleanup drop migration is deferred to post-acceptance.
- Legacy Laravel infrastructure tables (`sessions`, `jobs`, `migrations`, `cache`) remain untouched so PHP and Rust can coexist safely during staging.

## 2. Cutover Procedure (Requires Explicit Human G2 Approval)
1. Take full logical backup via `deploy/windows/backup.ps1` (`mysqldump --single-transaction --routines --triggers --default-character-set=utf8mb4`) + verify SHA-256 checksum.
2. Restore backup onto staging DB (`easyconnect_rust_staging`) and verify row counts & table checksums.
3. Run additive SQLx migrations (`ec_sessions`, `ec_background_jobs`) — idempotent `CREATE TABLE IF NOT EXISTS`.
4. Verify `health/live`, `health/ready`, `/metrics`, and smoke-test auth (legacy `$2y$` Bcrypt login), classroom, and examination flows.
5. Only after G2 sign-off: enable brief maintenance window, perform final incremental sync if needed, switch Apache Reverse Proxy to `127.0.0.1:8091`, and run production smoke tests.

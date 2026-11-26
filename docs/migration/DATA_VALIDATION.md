# EasyConnect — Database Backup, Restore & Data Validation Report

> **Date:** 2026-11-26 | **MySQL Version:** `8.0.46` (`utf8mb4_unicode_ci`) | **Status:** `PASS` (Local Staging Drill Verified)

## 1. Automated Backup & Restore Drill (`FACT`)
- **Script:** `deploy/windows/backup.ps1` (`mysqldump --single-transaction --routines --triggers --default-character-set=utf8mb4`)
- **Artifact SHA-256:** `6CB859A2420CED15218AB24FAC02B43D32E4CCBC065B427520093DFBE706E207`
- **Restore Verification (`easyconnect` → temporary `easyconnect_rust_restore_test` → dropped after verify):**
  - Base Tables: **`84` → `84`** (100% parity)
  - `users` row count: **`26` → `26`** (100% parity; 18 `$2y$` Bcrypt + 8 `NULL` Google-only)
  - Foreign Keys: **`146`** intact
  - Charset/Collation: **`utf8mb4` / `utf8mb4_unicode_ci`** preserved

## 2. Additive Staging Migration Validation (`easyconnect_rust_staging`)
- Core tables preserved untouched: **84** (including archived `student_connection_codes`, never queried by Rust).
- Additive Rust tables applied via SQLx (`_sqlx_migrations`):
  - `ec_sessions` (host-only server-side sessions)
  - `ec_background_jobs` (durable Tokio worker queue)
- Type compatibility verified on live MySQL:
  - All Laravel `TIMESTAMP` columns decoded via `chrono::DateTime<Utc>`.
  - All `DECIMAL(5,2)` / `DECIMAL(12,2)` columns decoded via `rust_decimal::Decimal`.
  - Zero InnoDB gap-lock deadlocks under parallel multi-teacher transactions.

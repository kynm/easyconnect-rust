# EasyConnect Rust — Production Operations Runbook (Windows)

## 1. Service Topology
- **Rust Backend:** Loopback-only `127.0.0.1:8091` (`easyconnect-server.exe`) managed by WinSW Windows Service (`EasyConnectRust`).
- **Reverse Proxy:** Apache 2.4 (`deploy/apache/easyconnect-rust.conf`) proxies `https://connect.easycheck.io.vn/` → `http://127.0.0.1:8091/`, blocking public access to `/metrics` (`Require local`).
- **Database:** MySQL 8 (`utf8mb4_unicode_ci`), pool bounded to `DATABASE_MAX_CONNECTIONS=10`.
- **Zero PHP Runtime Dependency:** EasyConnect Rust runs independently without affecting other PHP applications on the same Windows/Laragon host.

## 2. Health & Monitoring Endpoints
- `GET /health/live` (and `/up`) → HTTP 200 `{ "status": "ok" }`
- `GET /health/ready` → HTTP 200 `{ "status": "ready" }` (verifies live MySQL ping) or HTTP 503
- `GET /metrics` (loopback only) → Prometheus exposition format (`easyconnect_http_requests_total`, `easyconnect_http_errors_5xx_total`, `easyconnect_db_pool_connections`, `easyconnect_exam_autosave_total`, `easyconnect_exam_submit_total`, `easyconnect_process_uptime_seconds`) — zero PII labels.

## 3. Standard Release & Rollback Commands
- Backup DB: `deploy/windows/backup.ps1`
- Deploy release: `deploy/windows/deploy.ps1 -SourceBinary .\target\release\easyconnect-server.exe`
- Health check: `deploy/windows/health-check.ps1`
- Rollback release: `deploy/windows/rollback.ps1 -TargetReleaseDir D:\services\easyconnect\releases\<stamp>`

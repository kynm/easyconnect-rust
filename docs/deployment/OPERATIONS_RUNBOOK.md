# EasyConnect Rust — Production Operations Runbook (Windows)

## 1. Service Topology
- **Rust comparison site** serves `https://connectrust.easycheck.io.vn` through Cloudflare Tunnel, Apache on `127.0.0.1:8092`, and Rust on `127.0.0.1:8091`. The existing PHP baseline is at `https://connect.easycheck.io.vn`.
- **Windows service** uses WinSW with the comparison service name `EasyConnectRustComparison` and root `D:\services\easyconnect-rust-comparison`.
- **Apache** serves the comparison hostname, denies `/metrics` and Swagger through the tunnel, and sends `X-Robots-Tag: noindex, nofollow, noarchive`. Collect metrics directly on port 8091.
- **Database:** MySQL 8 (`utf8mb4_unicode_ci`), pool bounded to `DATABASE_MAX_CONNECTIONS=10`.
- **Zero PHP Runtime Dependency:** EasyConnect Rust runs independently without affecting other PHP applications on the same Windows/Laragon host.

## 2. Health & Monitoring Endpoints
- `GET /health/live` (and `/up`) → HTTP 200 `{ "status": "ok" }`
- `GET /health/ready` → HTTP 200 `{ "status": "ready" }` (verifies live MySQL ping) or HTTP 503
- `GET /metrics` (loopback only) → Prometheus exposition format (`easyconnect_http_requests_total`, `easyconnect_http_errors_5xx_total`, `easyconnect_db_pool_connections`, `easyconnect_exam_autosave_total`, `easyconnect_exam_submit_total`, `easyconnect_process_uptime_seconds`) — zero PII labels.

## 3. Prepare a comparison release

1. Build the Rust server with `cargo build --workspace --release --locked` and the Vue app with `npm ci` and `npm run build` in `frontend`. Package `target/release/easyconnect-server.exe` and `frontend/dist` in the same timestamped release directory.
2. Use an isolated MySQL schema named `easyconnect_rust_comparison` with the EasyConnect base schema and synthetic data. Provision a MySQL account scoped to that schema. The current binary runs SQLx migrations on startup and also starts the quiz expiry worker.
3. Copy `deploy/windows/comparison.env.example` to `D:\services\easyconnect-rust-comparison\shared\config\.env` and set the comparison database credentials and a random session secret. Grant the service identity access to that file, the release and `shared\storage`. To test Google sign-in or Drive, configure separate staging credentials and register the exact callback URLs in that file.
4. Put WinSW at `D:\services\easyconnect-rust-comparison\scripts\winsw.exe`. Point the `current` junction at the packaged release, then run `deploy/windows/install-service.ps1 -ServiceRoot D:\services\easyconnect-rust-comparison -ServiceName EasyConnectRustComparison` and start the service. Check readiness with `deploy/windows/health-check.ps1`.

## 4. Publish the comparison hostname

1. Enable Apache's `proxy`, `proxy_http`, `headers`, `authz_core`, and `log_config` modules. Load `deploy/apache/easyconnect-rust.conf` once and validate with `httpd -t` before applying the approved configuration. Keep both comparison ports bound to loopback. Verify the origin with `curl.exe -f -H "Host: connectrust.easycheck.io.vn" http://127.0.0.1:8092/health/ready`.
2. In the Cloudflare Tunnel serving this host, add a published application route for `connectrust.easycheck.io.vn` to `http://127.0.0.1:8092`. Preserve the public hostname in the origin request or set `httpHostHeader` to `connectrust.easycheck.io.vn`. Require HTTPS at the edge and bypass edge caching for this hostname. Apply the HTTPS and cache settings to this hostname only. [Cloudflare Tunnel routing](https://developers.cloudflare.com/tunnel/concepts/routing/) · [Origin parameters](https://developers.cloudflare.com/tunnel/reference/origin-parameters/)
3. Verify the new public DNS and TLS, then check `/`, `/login`, `/health/ready`, and `/manifest.webmanifest` over HTTPS. Expect `403` for `/metrics`. Verify login with a synthetic account and confirm the `easyconnect_rust_session` cookie has `Secure` and `HttpOnly` with no `Domain` attribute. Apache or Cloudflare changes affecting production traffic require explicit human G2 approval.

## 5. Roll back the comparison release

Remove only the comparison route and its DNS record to withdraw the site. To restore a previous build, point `current` back to a release containing both artifacts and run the health check after restarting `EasyConnectRustComparison`. The existing `deploy/windows/rollback.ps1` can switch the junction when invoked with the comparison service root, service name and previous release directory.

## 6. Local verification on 2026-11-27

The current working tree passed Rust formatting, Clippy with warnings denied, 28 Rust tests against the comparison schema, and the locked release build. Vue typecheck, both Vitest tests, and the Vite build passed.

The release binary and Apache comparison configuration passed local HTTP checks for the home page, login, health, manifest and sitemap. Apache returned `403` for metrics, Swagger and requests with the PHP hostname. A synthetic login returned the comparison cookie with `Secure`, `HttpOnly` and no `Domain` attribute. Edge verified the PWA install guide at 390 px and 1366 px.

The public DNS lookup returned no address record. Public HTTPS, the Tunnel route and the WinSW service are pending.

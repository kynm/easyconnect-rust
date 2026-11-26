# EasyConnect — Rust + Vue 3 Edition

Independent modular-monolith rebuild of EasyConnect (`https://connect.easycheck.io.vn/`) with zero PHP runtime dependency and zero EasyCheck API integration.

## Architecture
- **Backend (`backend/`)**: Rust Stable (Edition 2024), Axum 0.8, Tokio, SQLx (MySQL 8), Serde, Tower/Tower-HTTP, Utoipa OpenAPI, Tracing JSON logs, Argon2id + legacy PHP Bcrypt `$2y$` verification, AES-256-GCM + read-only Laravel `Crypt` compat.
- **Frontend (`frontend/`)**: Vue 3, TypeScript, Vite 6, Vue Router, Pinia, Tailwind CSS, PWA (`vite-plugin-pwa`).
- **Database**: MySQL 8 (`utf8mb4_unicode_ci`), preserving existing 74 core tables + additive Rust tables (`ec_sessions`, `ec_background_jobs`, `_sqlx_migrations`).

## Quick Start (Staging / Local)
```powershell
# 1. Configure environment (never commit .env)
Copy-Item .env.example .env

# 2. Verify backend
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --workspace --locked

# 3. Run backend (loopback 127.0.0.1:8091)
cargo run --bin easyconnect-server

# 4. Build frontend
cd frontend
npm ci
npm run typecheck
npm run build
```

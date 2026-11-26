# EasyConnect Rust — Staging Performance Benchmark Report

> **Date:** 2026-11-26 | **Binary:** `target/release/easyconnect-server.exe` (MSVC optimized)
> **Conditions:** Windows local staging host, loopback `127.0.0.1:8099`, MySQL `8.0.46` (`easyconnect_rust_staging`, 84+2 tables), `DATABASE_MAX_CONNECTIONS=10`, `RUST_LOG=warn`, Node.js `v22.21.0` load harness (`scripts/benchmark-staging.mjs`).

## 1. Live Measured Results (`FACT`)

| Endpoint | Concurrency | Total Reqs | HTTP 200 | HTTP 5xx | Throughput (RPS) | p50 (ms) | p95 (ms) | p99 (ms) | Target (p95 ≤ 150ms, 5xx ≤ 0.1%) |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---|
| `GET /health/ready` (DB `SELECT 1`) | 50 | 200 | 200 | **0** | 2,053.7 | 20.33 | 39.16 | 45.67 | **PASS** |
| `GET /api/v1/packages` (MySQL query) | 50 | 200 | 200 | **0** | 2,420.3 | 22.22 | **26.94** | 27.47 | **PASS** |
| `GET /health/ready` (DB `SELECT 1`) | 100 | 400 | 400 | **0** | 3,433.2 | 23.02 | 52.16 | 55.27 | **PASS** |
| `GET /api/v1/packages` (MySQL query) | 100 | 400 | 400 | **0** | 3,606.2 | 26.73 | **32.91** | 38.17 | **PASS** |
| `GET /health/ready` (DB `SELECT 1`) | 300 | 1,200 | 1,200 | **0** | 4,472.6 | 52.24 | 127.01 | 134.52 | **PASS** |
| `GET /api/v1/packages` (MySQL query) | 300 | 1,200 | 1,200 | **0** | **4,619.4** | 60.42 | **72.63** | 86.06 | **PASS** |

## 2. Scope & Measurement Limitations (Honest Disclosure)
- Measurements were taken over local loopback against `easyconnect_rust_staging` (small staging dataset, no WAN/Cloudflare RTT, read-only endpoints).
- Authenticated write-heavy exam autosave/submit 300–500 concurrent user load tests and sustained RAM profiling under Apache Reverse Proxy + Cloudflare Tunnel remain required on the dedicated staging host (`rust.connect.easycheck.io.vn`) before G2 production cutover.

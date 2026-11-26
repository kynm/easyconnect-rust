# EasyConnect Rust — Browser E2E Verification Report (6 Viewports)

> **Date:** 2026-11-26 | **Browser:** Microsoft Edge (`C:/Program Files (x86)/Microsoft/Edge/Application/msedge.exe`)
> **Server:** Live `target/release/easyconnect-server.exe` on `http://127.0.0.1:18091` serving both Rust REST API and built Vue 3 SPA (`frontend/dist`) against `easyconnect_rust_staging` MySQL 8.0.46.

## 1. Execution Results (`FACT` — Wave A Updated)
- **Harness:** `scripts/e2e-browser-6viewports.mjs`
- **Viewports Tested (6):** `360px`, `390px`, `430px`, `768px`, `1366px`, `1920px`
- **Routes Tested (18):** `/`, `/pricing` (live MySQL `/api/v1/packages`), `/login`, `/register`, `/gioi-thieu`, `/tinh-nang`, `/hoc-sinh`, `/trung-tam-giao-duc`, `/ket-qua-hoc-tap`, `/huong-dan-cai-dat`, `/huong-dan`, `/huong-dan/giao-vien/bat-dau`, `/faq`, `/bao-mat`, `/support`, `/privacy-policy`, `/terms-of-service`, `/data-deletion`
- **Total Checks:** **`108 / 108 PASS`** (`failedCount: 0`)
- **Horizontal Overflow (`scrollWidth > clientWidth`):** **`0`**
- **Broken Images (`naturalWidth === 0`):** **`0`** (official EasyConnect logos + public illustrations loaded)
- **Console / Page JS Errors:** **`0`**
- **Outbound Requests to `api.easycheck.io.vn`:** **`0`**
- **Vitest Unit Suite (`npm run test`):** **`2 / 2 PASS`** (`src/__tests__/router.spec.ts`)
- **Rust Test Suite (`cargo test --workspace --locked`):** **`17 / 17 PASS`** (13 unit + 4 live staging MySQL tests)

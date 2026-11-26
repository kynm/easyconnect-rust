# EasyConnect Rust — Automated Test Matrix

> **Last Verified:** 2026-11-26 | **Target:** `d:\laragon\www\easyconnect-rust\` | **Database:** `easyconnect_rust_staging` (MySQL 8.0.46)

| Test ID | Layer | Module | Verification Scope | Status |
|---|---|---|---|---|
| `UT-SEC-01` | Unit | `security::password` | Argon2id hash/verify roundtrip & no-rehash check | **PASS** |
| `UT-SEC-02` | Unit | `security::password` | Legacy PHP Bcrypt `$2y$` verification & transparent rehash flag | **PASS** |
| `UT-SEC-03` | Unit | `security::crypto` | AES-256-GCM token encrypt/decrypt roundtrip | **PASS** |
| `UT-SEC-04` | Unit | `security::crypto` | Read-only Laravel `Crypt` (AES-256-CBC + HMAC-SHA256 + PHP string unwrap) compat | **PASS** |
| `UT-SEC-05` | Unit | `security::audit` | Recursive payload redaction (`password`, `refresh_token` → `[REDACTED]`) | **PASS** |
| `UT-DRV-01` | Unit | `integrations::google_drive` | Chunk size alignment (256 KiB) & clamping (256 KiB–256 MiB) | **PASS** |
| `UT-DRV-02` | Unit | `integrations::google_drive` | Magic byte validation & rejection of `.php`, `.svg`, PE `MZ`, path traversal | **PASS** |
| `GM-EXM-01` | Golden Master | `modules::examinations` | Strip `is_correct` from active `IN_PROGRESS` attempt options (`EC-QUIZ-003`) | **PASS** |
| `GM-EXM-02` | Golden Master | `modules::examinations` | Single-choice scoring parity (`Decimal(5,2)`, blank, wrong, correct) | **PASS** |
| `GM-EXM-03` | Golden Master | `modules::examinations` | Multiple-choice exact-set matching parity | **PASS** |
| `IT-SYS-01` | Integration (MySQL) | `app` | `/health/live`, `/health/ready`, `/metrics` (`noindex` header) | **PASS** |
| `IT-EC-01` | Security (MySQL) | `EasyCheck Removal` | HTTP 404 on `/api/v1/attendance`, `/auth/google/link`, `/portal/connect.html`, `/diem-danh`, `/hoc-phi`, `/phu-huynh`, `/easyconnect-va-easycheck` | **PASS** |
| `IT-AUTH-01` | Integration (MySQL) | `modules::auth` + `classrooms` | Register teacher (auto FREE plan, 192-bit recovery code, host-only `HttpOnly` cookie, zero internal `id`) → create class (6-char code) → register student → join class → IDOR roster `403` → teacher roster `200` → logout `401` | **PASS** |
| `IT-EXM-01` | Integration (MySQL) | `examinations` + `question_bank` + `roadmaps` | Create question → create quiz → assign to class → reject deleting assigned quiz (`409`) → student starts attempt (zero `is_correct` leakage) → autosave → submit (`5.00`) → idempotent re-submit → teacher score adjust (`4.50` + audit log) → paginated gradebook (25/page) | **PASS** |
| `IT-SEO-01` | Integration (MySQL) | `public_pages` | `/robots.txt`, `/sitemap.xml`, `/llms.txt` HTTP 200 & zero legacy EasyCheck URLs | **PASS** |
| `FE-BLD-01` | Frontend | `frontend/` | `vue-tsc --noEmit` (strict TypeScript), `vitest run` (`2/2`), & `vite build` (`107 modules`) + PWA `sw.js` | **PASS** |
| `UT-IMP-01` | Unit | `question_bank::parser` | Pure-Rust `.docx` (`zip` + `quick-xml`), `.xlsx` (`sharedStrings.xml` + `sheet1.xml`), and `.txt` exam parsing | **PASS** |
| `IT-WB-01` | Integration (MySQL) | `auth` + `classrooms` + `resources` | Profile rename, security info, 192-bit offline recovery code, `/j/:token` invite lookup, student comments, multipart PDF upload + HTTP `206 Partial Content` Range download, class archive, standalone `/api/v1/dashboard` | **PASS** |
| `E2E-6VP-01` | Browser E2E (Edge) | Single Rust binary + Vue SPA | 20 public/auth routes + 11 authenticated Teacher routes × 6 viewports (`360/390/430/768/1366/1920px`) = **`186/186 PASS`**, `0` overflow, `0` broken images, `0` EasyCheck requests | **PASS** |

# Alphabet Tracker — Phased Implementation Plan

* **Source Design:** [design_draft.md](../design_draft.md)
* **Workspace Rules:** [.antigravityrules](../.antigravityrules)
* **Dependency Rule:** Phase 1 is completely self-contained and has zero dependency on Phase 2. Every sub-phase depends only on the preceding sub-phases.

---

## Mandatory Quality Gate (Every Sub-Phase)

Per `.antigravityrules`, every sub-phase MUST pass all gates before commit or completion:
1. **Backend:** `cargo fmt --check`, `cargo clippy -- -D warnings`, `cargo test`
2. **Frontend:** `npm run lint`, `npx tsc --noEmit`
3. **E2E (Autogrowing):** New or updated Playwright tests (`npx playwright test`) covering all new routes/behaviors
4. **API & Security:** Structured errors `{ error: { code, message, field? } }` (`400`/`401`/`403`/`404`/`409`/`422`/`500`), zero auth tokens in `localStorage`, thin frontend (all rules/calculations in Rust)

---

## Phase 1: Core Application (Independent of Phase 2)

### Phase 1.1 — Foundation, Database & Observability
*Depends on: Nothing*

1. **PostgreSQL Schema & Migrations (`backend/migrations/0001_init.sql`):**
   - Enable `btree_gist`.
   - Create `staff`, `sessions`, `categories`, `time_blocks` (with `EXCLUDE USING gist` overlap constraint and `CHECK` constraints), `time_block_attachments` (S3 keys, filename, content_type, size_bytes), `time_block_audit_logs` (append-only), and `support_tickets` (S3 screenshot keys).
   - Add indexes: `staff(manager_id)`, `sessions(expires_at)`, `time_blocks(staff_id, work_date)`, `time_blocks(snapshot_manager_id, work_date)`, `time_block_audit_logs(time_block_id)`, `time_block_audit_logs(created_at)`.
2. **Rust Backend Core (`backend/src/main.rs`):**
   - Bounded `sqlx::PgPool` with `statement_timeout`, `sqlx::migrate!()` on startup, request timeouts, payload size limits, security headers (`X-Content-Type-Options: nosniff`, `X-Frame-Options: DENY`), and graceful shutdown.
   - `tracing` JSON structured logging with `request_id`.
   - Unified error type returning `{ error: { code, message, field? } }`.
3. **Docker Compose & Frontend Scaffold (`docker-compose.yml`, `frontend/`):**
   - Enable the `backend` service in `docker-compose.yml` alongside `postgres` and `frontend` for local development.
   - Migrate `frontend/` from static vanilla JS to **React + TypeScript + Vite**, preserving the existing layout/styles and configuring ESLint, `tsc --noEmit`, and Playwright.

### Phase 1.2 — Authentication & RBAC
*Depends on: Phase 1.1*

1. **Google OAuth 2.0 / OIDC (`hd=alphabet.school`):**
   - `GET /api/auth/google` (generates `state`, `nonce`, PKCE `code_verifier` in `HttpOnly; Secure; SameSite=Lax` cookie).
   - `GET /api/auth/google/callback` (verifies `email_verified`, `@alphabet.school`, matches active `staff` by `LOWER(email)`, binds/verifies `google_sub`, creates `sessions` row, sets `sid` cookie).
   - `POST /api/auth/logout` and `GET /api/auth/me`.
   - First-admin bootstrap via `SEED_ADMIN_EMAIL` env var + periodic expired-session cleanup task.
   - Rate limiting on `/api/auth/*`.
2. **RBAC Middleware & Frontend Auth:**
   - Enforce `Staff`, `Manager`, and `Admin` roles in Rust middleware.
   - Replace simulated login and role switcher with real `/login` OAuth redirect and `/api/auth/me` session hydration.
   - **E2E:** Login redirect, `/api/auth/me` 401/200, role-based route guards.

### Phase 1.3 — Categories & Two-Pass Bulk Staff Import
*Depends on: Phase 1.2 (Admin RBAC)*

1. **Categories API:**
   - `GET/POST/PATCH /api/admin/categories` with soft-delete (`archived_at`).
2. **Two-Pass CSV Import:**
   - `POST /api/admin/staff/import/preview` (5 MB cap, rate-limited, returns `{ valid_count, errors, payload_hash }`).
   - `POST /api/admin/staff/import/commit` (verifies `payload_hash`, upserts `staff`, resolves `manager_id`, runs DFS cycle detection in one transaction).
3. **Frontend (`/admin/import`):**
   - Wire CSV upload, dry-run error table, and commit confirmation.
   - **E2E:** Valid import, cycle detection rejection, malformed CSV row reporting.

### Phase 1.4 — Time-Block Logging, IST Cutoff & Audit Trail
*Depends on: Phase 1.2 (Auth) & Phase 1.3 (Categories)*

1. **Time-Blocks API:**
   - `GET /api/time-blocks?from=YYYY-MM-DD&to=YYYY-MM-DD` (max 90-day range).
   - `POST /api/time-blocks` (derives `work_date` in `Asia/Kolkata`, captures `snapshot_manager_id`, returns `409` on overlap).
   - `PATCH /api/time-blocks/:id` & `DELETE /api/time-blocks/:id` (computes `work_date < today_ist` server-side; sets `edited_after_cutoff = true` and appends to `time_block_audit_logs`).
   - `POST /api/time-blocks/:id/attachments` (multiple file uploads to AWS S3 with size/type validation; stores S3 keys in `time_block_attachments`).
2. **Unit/Integration Tests (`sqlx::test`):**
   - IST midnight boundary (`23:59:59 IST` vs `00:00:01 IST`), overlap `409`, and audit log immutability.
3. **Frontend (`/calendar`):**
   - Replace hardcoded `timeBlocks` with `/api/time-blocks` CRUD, category selector, multiple S3 file attachments, and `edited_after_cutoff` badge.
   - **E2E:** Create/edit/delete block, overlap error handling, post-cutoff badge display.

### Phase 1.5 — Manager & Admin Dashboards + Exports
*Depends on: Phase 1.4 (Time-Block Data)*

1. **Manager Team Logs:**
   - `GET /api/manager/team-logs?from=YYYY-MM-DD&to=YYYY-MM-DD` using `WITH RECURSIVE` over `staff.manager_id` / `snapshot_manager_id` with pagination.
2. **Admin Productivity & Exports:**
   - `GET /api/admin/productivity?from=YYYY-MM-DD&to=YYYY-MM-DD` (max 90d, indexed aggregations for logged vs. `expected_daily_minutes` and category breakdowns).
   - `GET /api/admin/export?from=YYYY-MM-DD&to=YYYY-MM-DD` (streaming `text/csv` with formula-injection escaping for `=`, `+`, `-`, `@`).
3. **Frontend (`/team`, `/admin/dashboard`):**
   - Wire Manager view, Admin KPI/category bars, CSV download, and `@media print` PDF export.
   - **E2E:** Manager recursive visibility, Admin dashboard metrics, CSV export download.

### Phase 1.6 — Admin Bug Reporter & Graviton CI/CD
*Depends on: Phase 1.5*

1. **In-App Bug Reporter (Admin-Only):**
   - `POST/GET/PATCH /api/admin/tickets` (5 MB cap, rate-limited).
   - Frontend widget with inline "How to Use" guide, throttled viewport PNGs (max 8), scrubbed last 20 `fetch` calls, console errors, and `/admin/tickets` **Copy Debug Bundle**.
2. **Graviton (`linux/arm64`) Build & Deploy:**
   - Multi-stage `Dockerfile` (`rust:1-slim` → `debian:bookworm-slim`), GitHub Actions on `ubuntu-24.04-arm` with AWS OIDC → ECR → SSM deploy to `staging` and `production` (`t4g`/`c7g` + RDS `db.t4g`).
   - **E2E:** Admin ticket submission + `arm64` container smoke test.

---

## Phase 2: AI Integration (Strictly After Phase 1)
*Depends on: Phase 1.5 (indexed `time_blocks` + `categories` aggregations) & Phase 1.6 (production telemetry)*

1. **Pre-Aggregated SQL Metrics:** Build summary queries over `time_blocks` and `categories` (compact JSON only, no raw PII sent to LLMs).
2. **Trend Graphs & Advisory Insights:** Add productivity trend visualizations (up/down) and human-in-the-loop pattern insights on `/admin/dashboard`.

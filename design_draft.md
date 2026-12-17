# Alphabet Tracker — Design Document

* **Author:** chetan
* **Date:** 2026-12-13
* **Status:** Draft (In Progress)
* **Source RFC:** [docs/designs/alphabet-tracker.md](docs/designs/alphabet-tracker.md)

---

## The Problem

Schools and organizations need a structured way to track daily staff activity without forcing rigid, high-friction forms or relying on fragmented spreadsheets and chat messages. Off-the-shelf tools like Kimai carry heavy legacy monoliths (PHP/Symfony/Twig) that are costly to reskin for school-specific workflows and hard to extend with custom org-hierarchy imports and future AI analytics.

Staff need a fast, Toggl-style time-block calendar where they can log work throughout the day or at night without artificial lockouts, while managers and administrators need hierarchical visibility, an audit trail for late edits, and organization-wide productivity dashboards.

---

## Overview

**Alphabet Tracker** is a generic, role-agnostic staff time-block activity and productivity tracking web application, initially deployed for a school.

- **Phase 1 (Visual-Only Core):**
  - **Bulk Staff & Hierarchy Import:** Admins upload CSV rosters to create or update staff, roles (`Staff`, `Manager`, `Admin`), and reporting trees with cycle detection and dry-run previews.
  - **Time-Block Daily Logging:** Staff log discrete time blocks (`start_at`, `end_at`, `activity`, `category_id`) on a calendar view. Same-day submission in `Asia/Kolkata` (IST) is open; post-midnight edits are allowed and marked with an `edited_after_cutoff` visual badge backed by an append-only audit log.
  - **Hierarchy & Admin Dashboards:** Managers view direct/indirect reports' time blocks; Admins view organization-wide logged vs. expected hours, category breakdowns, and export CSV/PDF reports.
- **Phase 2 (AI Integration):**
  - AI-powered productivity trend graphs (up/down) and pattern insights built on pre-aggregated SQL metrics with human-in-the-loop review.
- **Target Platform & Stack:**
  - Rust backend, React frontend, and PostgreSQL, compiled and deployed for **AWS Graviton (`arm64` / `aarch64`)**.

---

## Goals

1. **Low-Friction Daily Logging:** Enable staff to log, edit, and submit time blocks anytime on the same IST calendar day, with automatic `created_at` and `updated_at` timestamps.
2. **Transparent Late-Edit Auditing:** Allow post-midnight edits without blocking staff, while flagging them with `edited_after_cutoff` and recording an immutable audit trail.
3. **Accurate Hierarchy Visibility:** Support bulk CSV staff import with cycle detection and manager-staff reporting relationships.
4. **Fast Visual Dashboards:** Deliver Phase 1 Manager and Admin dashboards (logged vs. expected hours, category breakdowns, CSV/PDF exports) via indexed PostgreSQL queries on `time_blocks`.
5. **Graviton-Native Deployment:** Ensure all backend binaries, container images, and dependencies build and run natively on AWS Graviton (`aarch64-unknown-linux-gnu` / `linux/arm64`).

---

## Non-Goals

1. **No Full Approval State Machine in Phase 1:** Post-midnight edits will not route through `pending_approval`/`approved`/`rejected` queues; the `edited_after_cutoff` badge and audit log suffice.
2. **No Automated Punitive AI Scoring:** Phase 2 AI insights are strictly advisory with human-in-the-loop oversight.
3. **No Biometric/Gate Hardware Integration in Phase 1:** Arrival/working hours are tracked via time-block logs.
4. **No Multi-Tenant SaaS Billing in Phase 1:** Designed for single-organization deployment initially.

---

## Technical Plan

### 1. System Architecture (AWS Graviton `arm64`)

```mermaid
flowchart LR
    User["Staff / Manager / Admin (Browser)"] -->|HTTPS| FE["React SPA (Vite + TS)"]
    FE -->|REST JSON| API["Rust Backend (Axum + Tokio, linux/arm64)"]
    API -->|SQLx| DB[("PostgreSQL 16 (Graviton arm64)")]
    API -->|HTTP Stream| CSV["CSV / PDF Export"]
```

- **Backend:** Rust (`axum`, `sqlx`, `tokio`, `chrono-tz`, `serde`, `csv` for imports). Compiled natively or cross-compiled to `aarch64-unknown-linux-gnu` in a single `linux/arm64` Docker image for AWS Graviton (ECS Fargate Graviton / EC2 `t4g`/`c7g`), serving both `/api/*` and the static Vite bundle.
- **Frontend:** React + TypeScript + Vite. Routes: `/login` (Google Sign-In), `/calendar` (custom CSS Grid 24-hour time-block calendar), `/team` (Manager view), `/admin/import`, `/admin/dashboard`.
- **Database:** PostgreSQL 16 on AWS RDS Graviton (`db.t4g`) with `CREATE EXTENSION IF NOT EXISTS btree_gist;`.

### 2. PostgreSQL Data Model

- **`staff`**: `id (UUID PK)`, `employee_id (TEXT UNIQUE)`, `email (TEXT UNIQUE)`, `google_sub (TEXT UNIQUE NULL)`, `name (TEXT)`, `role (ENUM: staff|manager|admin)`, `manager_id (UUID FK -> staff.id)`, `expected_daily_minutes (INT DEFAULT 480)`, `is_active (BOOL)`, `created_at`, `updated_at`. Index: `(manager_id)`.
- **`sessions`**: `id (UUID PK)`, `staff_id (UUID FK -> staff.id)`, `token_hash (TEXT UNIQUE)`, `expires_at (TIMESTAMPTZ)`, `created_at (TIMESTAMPTZ)`. Index: `(expires_at)` (purged periodically by background task).
- **`categories`**: `id (UUID PK)`, `name (TEXT UNIQUE)`, `archived_at (TIMESTAMPTZ NULL)`.
- **`time_blocks`**: `id (UUID PK)`, `staff_id (UUID FK)`, `work_date (DATE)` (derived server-side from `start_at` in `Asia/Kolkata`), `start_at (TIMESTAMPTZ)`, `end_at (TIMESTAMPTZ)`, `activity (TEXT)`, `category_id (UUID FK)`, `edited_after_cutoff (BOOL DEFAULT FALSE)`, `snapshot_manager_id (UUID NULL)` (captured on `INSERT` from `staff.manager_id`, preserved on `UPDATE`), `created_at`, `updated_at`.
  - Constraints: `CHECK (end_at > start_at)`, `CHECK (end_at - start_at <= INTERVAL '24 hours')`, and `EXCLUDE USING gist (staff_id WITH =, tstzrange(start_at, end_at, '[)') WITH &&)` to reject overlapping blocks. Blocks spanning IST midnight are attributed to `start_at`'s `work_date`.
  - Indexes: `(staff_id, work_date)`, `(snapshot_manager_id, work_date)`.
- **`time_block_attachments`**: `id (UUID PK)`, `time_block_id (UUID FK -> time_blocks.id ON DELETE CASCADE)`, `s3_key (TEXT)`, `filename (TEXT)`, `content_type (TEXT)`, `size_bytes (BIGINT)`, `created_at (TIMESTAMPTZ)`. Index: `(time_block_id)`.
- **`time_block_audit_logs`** (Append-Only): `id (UUID PK)`, `time_block_id (UUID)`, `actor_id (UUID)`, `action (create|update|delete)`, `old_payload (JSONB)`, `new_payload (JSONB)`, `cutoff_decision (TEXT)`, `created_at (TIMESTAMPTZ)`. Indexes: `(time_block_id)`, `(created_at)`.

### 3. Key Mechanisms & APIs

1. **Auth (`/api/auth/*` — Server-Handled Google OAuth 2.0 / OIDC Only):**
   - `GET /api/auth/google` → generates `state`, `nonce`, and PKCE `code_verifier`, stores them in a short-lived `HttpOnly; Secure; SameSite=Lax` cookie, and redirects to Google OAuth (`hd=alphabet.school`).
   - `GET /api/auth/google/callback` → validates `state`/`nonce`/PKCE, exchanges code server-side, verifies ID token (`email_verified == true`, `email.to_lowercase().ends_with("@alphabet.school")`), matches active `staff` row by `LOWER(email)` (rejects `403` if `google_sub` mismatches existing value; binds `google_sub` on first login), creates `sessions` row, sets `Set-Cookie: sid=...; HttpOnly; Secure; SameSite=Lax`, redirects to `/calendar` (or `403`). First-admin bootstrap via `SEED_ADMIN_EMAIL` env var on startup.
   - `POST /api/auth/logout` → `204` (deletes `sessions` row and clears `sid` cookie).
   - `GET /api/auth/me` → `200 { staff }` (or `401`). Frontend never touches OAuth tokens or `localStorage` for auth.
2. **IST Cutoff & Audit (`/api/time-blocks`):**
   - `GET /api/time-blocks?from=YYYY-MM-DD&to=YYYY-MM-DD` → `200 [{ id, work_date, start_at, end_at, activity, category_id, edited_after_cutoff, created_at, updated_at }]`.
   - `POST /api/time-blocks` (`{ start_at, end_at, activity, category_id }`) → `201 { block }` (or `409` on overlap, `400` on invalid range).
   - `PATCH /api/time-blocks/:id` / `DELETE /api/time-blocks/:id` → `200`/`204`. Server derives `work_date` from `start_at` in `Asia/Kolkata` and computes `today_ist = Utc::now().with_timezone(&Asia::Kolkata).date_naive()`. If `work_date < today_ist`, sets `edited_after_cutoff = true` and appends to `time_block_audit_logs`.
   - `POST /api/time-blocks/:id/attachments` → `201` (multi-file upload to AWS S3 with size/type validation; stores S3 keys in `time_block_attachments`).
3. **Two-Pass Bulk Staff Import (`/api/admin/staff/import/*`):**
   - Expected CSV headers: `employee_id,email,name,role,manager_employee_id,expected_daily_minutes`.
   - `POST /api/admin/staff/import/preview` (multipart CSV) → `200 { valid_count, errors: [{ row, field, message }], payload_hash }`.
   - `POST /api/admin/staff/import/commit` (multipart CSV + `payload_hash`) → `200 { upserted_count }` (or `400` on hash mismatch/cycle). Upserts `staff` (leaves omitted existing staff `is_active` unchanged), resolves `manager_id`, and runs DFS cycle detection in one DB transaction.
4. **Categories, Dashboards & Exports:**
   - `GET/POST/PATCH /api/admin/categories` → `200`/`201` (supports soft-delete via `archived_at`).
   - `GET /api/manager/team-logs?from=YYYY-MM-DD&to=YYYY-MM-DD` → `200` (`WITH RECURSIVE` over `staff.manager_id`, or `snapshot_manager_id` for historical views).
   - `GET /api/admin/productivity?from=YYYY-MM-DD&to=YYYY-MM-DD` → `200` (logged vs. `expected_daily_minutes`, category breakdowns; max 90-day range).
   - `GET /api/admin/export?from=YYYY-MM-DD&to=YYYY-MM-DD` → `200 text/csv` stream (max 90-day range; formula-injection escaping for `=`, `+`, `-`, `@`). PDF export uses browser `window.print()` / `@media print`.
5. **In-App Bug Reporter & Debug Bundle (Admin-Only):**
   - **Access:** Restricted to `Admin` role only (both UI widget and `POST/GET/PATCH /api/admin/tickets`).
   - **Built-In "How to Use" Guide:** Displayed inline inside the widget so no manual onboarding is needed:
     1. Click **Start Recording**
     2. Reproduce the issue (clicks, inputs, navigation)
     3. Click **Stop**, add a short note, and **Submit**
   - **Capture Scope (Photos + Context, No Video):** Viewport PNGs on Start, click/API error (throttled, max 8 PNGs), and Stop; action timeline; last 20 `fetch` requests/responses (with `request_id` and scrubbed `Cookie`/`Authorization`/`sid`); and console errors.
   - **Storage & Admin View:** Stored in `support_tickets` (`id`, `reporter_id`, `route`, `description`, `actions_json`, `network_json`, `console_json`, `screenshots` as S3 keys, `status`, `created_at`) with a 5 MB payload cap and rate limiting. `/admin/tickets` provides a one-click **Copy Debug Bundle** (structured Markdown/JSON) for instant debugging.
6. **Phase 2 AI Readiness:**
   - Phase 2 aggregates `time_blocks` + `categories` via SQL; only compact summary JSON is sent to LLMs.

---

## Alternatives Considered

1. **Forking Kimai (`kimai/kimai`):**
   - *Mechanism:* Fork PHP/Symfony/Twig monolith and customize templates/controllers.
   - *Rejected:* High UI/UX reskinning effort, Doctrine migration friction, and painful upstream merge conflicts compared to a clean Rust + React + PostgreSQL build.
2. **Full Post-Midnight Approval Queue (`pending_approval`/`approved`/`rejected`):**
   - *Mechanism:* Route any edit after midnight IST into a manager approval queue before it counts toward dashboards.
   - *Rejected for Phase 1:* Adds state-machine, diff-view, and notification overhead to a visual-only Phase 1. Replaced with `edited_after_cutoff` visual badge + append-only audit log.

---

## Security & Privacy

- **Backend-First Security Boundary (SDLC):** All authentication, OAuth token exchange, session management, RBAC, IST cutoff calculation, and validation live strictly in the Rust API. The React frontend is a thin presentation layer with zero auth tokens in `localStorage` and zero client-side security enforcement.
- **Authentication & RBAC:** Server-handled Google OAuth 2.0 / OIDC (`state` + `nonce` + PKCE) restricted to `@alphabet.school` (`hd=alphabet.school`, `email_verified`, `LOWER(email)`, `google_sub` lock) against pre-imported active `staff` records. HTTP-only `Secure`/`SameSite=Lax` session cookies. Role middleware enforces `Staff` (own records), `Manager` (recursive subordinates via `WITH RECURSIVE`), and `Admin` (org-wide + imports).
- **Server-Side Timezone Truth:** Cutoff (`work_date < today_ist`) is computed strictly on the server in `Asia/Kolkata`; client timestamps are logged for audit only, never trusted for policy.
- **Data Integrity:** `time_block_audit_logs` is append-only (no `UPDATE`/`DELETE` grants for app role).
- **API Validation & Error Schema:** All endpoints return consistent HTTP status codes (`400`, `401`, `403`, `404`, `409`, `422`, `500`) with structured JSON `{ error: { code, message, field? } }`. All inputs, date ranges (max 90d), and CSV payloads (5 MB max) are validated server-side.
- **Scale & Hardening (200+ Users):** Bounded `sqlx::PgPool` connections with `statement_timeout`, zero N+1 queries, pagination on list endpoints, request timeouts, rate limiting on `/api/auth/*` and `/api/admin/staff/import/*`, and security headers (`X-Content-Type-Options: nosniff`, `X-Frame-Options: DENY`).

---

## Observability & Operations

- **Structured Logging (`tracing`):** JSON logs with `request_id`, `user_id`, and cutoff decisions (`entry_id`, `work_date`, `cutoff_decision`).
- **Metrics:** p95/p99 API latency, CSV import success/error counts, and slow-query logging on hierarchy queries.
- **Graviton Build & CI/CD (GitHub Actions):** Multi-stage `Dockerfile` (`--platform=linux/arm64`, `rust:1-slim` → `debian:bookworm-slim`) built on native `ubuntu-24.04-arm` runners (no QEMU). GitHub Actions authenticates via AWS OIDC (`aws-actions/configure-aws-credentials`), pushes to ECR, and deploys via SSM + `docker compose` to two environments—**`staging`** (on `main` push) and **`production`** (on release tag / manual approval)—on Graviton EC2 (`t4g`/`c7g`) connected to separate RDS PostgreSQL (`db.t4g`) instances. Runtime secrets (RDS URL, Google OAuth `client_secret`, session key) are injected per environment from AWS SSM Parameter Store / Secrets Manager (`/alphabet-tracker/staging/*`, `/alphabet-tracker/production/*`). Forward-only `sqlx::migrate!()` runs automatically on backend startup before serving traffic.

---

## Testing & Rollout Plan

1. **Pre-Commit Quality Gates (Mandatory Every Commit):**
   - **Lint & Static Checks:** Run formatting, linting, and type checks before every commit (Rust: `cargo fmt --check`, `cargo clippy -- -D warnings`; Frontend: `eslint`, `tsc --noEmit`).
   - **Unit & Integration Tests:** Rust `sqlx::test` suite covering IST midnight boundary (`23:59:59 IST` vs `00:00:01 IST`), `edited_after_cutoff` flagging, two-pass CSV import with cycle detection, and `WITH RECURSIVE` manager visibility.
   - **E2E Test Suite (Autogrowing):** Create and execute end-to-end tests (Playwright) covering core Staff, Manager, and Admin flows before every commit. New features/bug fixes must add corresponding E2E test cases so coverage autogrows with the project.
2. **CI & Rollout:**
   - `arm64` container smoke test in CI before deployment.
   - Deploy Phase 1 to staging on AWS Graviton (`t4g`), run dry-run CSV import with school roster, verify Manager/Admin dashboards, then cut over to production.

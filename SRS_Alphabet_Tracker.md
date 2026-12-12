# Software Requirement Specification (SRS)
## Alphabet Tracker — AI-Powered Teacher Activity Tracking & Performance Management System

**Document Version:** 1.0  
**Date:** December 12, 2026  
**Prepared For:** School Management, Principal & Project Stakeholders  
**Status:** Proposal for Approval  

---

## 1. Project Overview

### 1.1 Purpose
**Alphabet Tracker** is a web-based, AI-powered Teacher Activity Tracking and Performance Management System designed to digitize, standardize, and simplify the daily operational monitoring of school teachers. The system replaces fragmented paper logs, spreadsheets, and informal messaging with a structured, auditable, and intelligent platform.

### 1.2 Scope
- **Teachers** log in daily to record attendance, arrival times, classes conducted, subjects/topics taught, classroom activities, student engagement observations, completed tasks, and challenges, submitting an end-of-day (EOD) report.
- **Principals / Main Administrators** gain real-time visibility into daily attendance, teaching progress, and workload distribution through a centralized dashboard.
- **AI Analysis Engine** evaluates submitted daily logs to generate clear, human-readable performance summaries, trend analyses, and actionable professional development recommendations—while preserving human-in-the-loop oversight for all evaluative decisions.

### 1.3 Objectives
1. Eliminate manual administrative overhead in collecting and reviewing daily teacher reports.
2. Provide leadership with timely, structured insights into classroom delivery, punctuality, and teacher workload.
3. Support teachers through constructive, data-informed feedback and early identification of classroom challenges.
4. Establish a secure, role-based, auditable record of teaching activities across academic terms.

---

## 2. User Roles and Access Management

Alphabet Tracker enforces strict Role-Based Access Control (RBAC). Users only access data and actions permitted by their assigned role.

| Role | Primary Responsibilities | Access Scope |
| :--- | :--- | :--- |
| **Teacher** | Record daily attendance/arrival, log teaching sessions & activities, note challenges, submit EOD reports, view personal history & feedback. | Own profile, own attendance, own daily activity logs, own AI summaries & admin feedback. |
| **Principal / Main Administrator** | Monitor school-wide attendance & working hours, review individual teacher reports, view AI summaries, compare trends, identify support needs, generate daily/weekly/monthly reports, manage teacher accounts. | All teacher records, reports, and analytics within their assigned school. |
| **Super Admin** *(Optional / Multi-School)* | Configure school-level settings, create/manage Principal & Admin accounts, define reporting rules & submission windows, manage global permissions & audit policies. | System-wide configuration, admin account management, security & audit settings. |

### 2.1 Role-Specific Functional Permissions
- **Teacher:**
  - Secure individual login (email/employee ID + password, optional MFA).
  - View personal dashboard (today's status, submission countdown, recent feedback).
  - Edit daily activity logs **only within the permitted submission window** (e.g., until 6:00 PM or a configurable cutoff; post-cutoff edits require an admin unlock request).
- **Principal / Main Administrator:**
  - Centralized administrative dashboard with real-time school metrics.
  - Activate/deactivate teacher accounts and assign classes/subjects.
  - Add administrative remarks or follow-up actions to any teacher's report.
  - Export daily, weekly, and monthly reports (PDF/CSV).
- **Super Admin:**
  - Configure academic terms, working hours, late-arrival thresholds, and EOD submission deadlines.
  - Manage administrator accounts and school-level feature toggles.

---

## 3. Teacher Daily Activity Tracking Module

### 3.1 Data Fields
| Field | Type | Required | Description |
| :--- | :--- | :--- | :--- |
| **Teacher Name & ID** | Auto-populated | Yes | Pulled from authenticated user profile. |
| **Date** | Date | Yes | Defaults to current working day. |
| **Login Time** | Timestamp | Yes | Automatically captured upon portal login. |
| **School Arrival Time** | Time | Yes | Entered by teacher (or synced from biometric/gate system if integrated). |
| **Classes Conducted** | Integer / List | Yes | Number of periods/sessions taught. |
| **Class & Grade Information** | Multi-select | Yes | Grade/Section (e.g., Grade 5-A, Grade 6-B). |
| **Subject Taught** | Dropdown / Tag | Yes | Subject(s) covered in each session. |
| **Topics Covered** | Text | Yes | Specific syllabus topics or lesson titles. |
| **Teaching Methods Used** | Multi-select | Yes | Lecture, Group Discussion, Lab/Practical, Visual Aids, Quiz, etc. |
| **Classroom Activities Conducted** | Text | No | Hands-on exercises, group work, demonstrations. |
| **Student Participation & Engagement** | Rating + Notes | Yes | Engagement level (e.g., High/Medium/Low) + brief observation. |
| **Assignments / Assessments Conducted** | Text | No | Homework assigned, class tests, or quizzes graded. |
| **Additional Responsibilities Performed** | Multi-select + Text | No | Substitution classes, assembly duty, parent calls, club supervision. |
| **Tasks Completed** | Checklist / Text | Yes | Non-teaching or prep tasks completed (lesson plans, grading). |
| **Challenges Encountered** | Text | No | Student comprehension gaps, resource shortages, behavioral issues. |
| **Remarks & Additional Notes** | Text | No | Any extra context for the Principal. |
| **End-of-Day Submission Time** | Timestamp | Yes | Automatically recorded when the teacher clicks **Submit EOD Report**. |

### 3.2 User-Friendly Entry & Submission Workflow
1. **Progressive / Session-Based Entry:** Rather than forcing teachers to remember everything at 4:00 PM, teachers can save **drafts** throughout the day after each period using quick-select dropdowns and tags.
2. **Smart Defaults:** Grade, subject, and scheduled classes auto-populate based on the teacher's timetable, requiring only confirmation or minor edits.
3. **One-Click EOD Submission:** At the end of the day, the teacher reviews a clean summary card, adds final tasks/challenges, and clicks **Submit Report**. Once submitted, the status changes from *Draft* to *Submitted* (locked after the submission window closes).

---

## 4. AI-Powered Teacher Performance Analysis

### 4.1 Core Capabilities
The AI Analysis Engine processes structured and unstructured daily logs to produce clear, narrative-driven insights for the Principal:
- **Daily Performance Summaries:** Concise synthesis of what the teacher accomplished, classes taught, and engagement levels.
- **Teaching Activity Analysis:** Variety of teaching methods used, syllabus pace, and alignment with scheduled classes.
- **Task Completion Analysis:** Ratio of planned/assigned duties vs. completed tasks, including additional responsibilities (e.g., substitutions).
- **Attendance & Punctuality Trends:** Tracking arrival times against school start times over days/weeks.
- **Classroom Engagement Observations:** Highlighting patterns in student participation across specific grades or subjects.
- **Consistency in Daily Reporting:** Tracking on-time EOD submissions vs. late or missed logs.
- **Identified Strengths & Areas Requiring Improvement:** Balanced, constructive observations.
- **Professional Development Suggestions:** Tailored recommendations (e.g., *"Consider interactive group activities for Grade 7 Science where engagement was rated low"*).
- **Anomaly / Pattern Alerts:** Flagging unusual patterns (e.g., sudden drop in engagement, repeated resource challenges, or consecutive late arrivals) for Principal review.

### 4.2 Ethical & Governance Guardrails (Mandatory)
> [!IMPORTANT]
> **Human-in-the-Loop Principle:**
> - The AI **must not** automatically label teachers as "weak" or "poor performers" based on limited daily logs.
> - Every AI report must clearly separate **Recorded Facts** (e.g., *"Arrived at 8:15 AM; taught 4 classes"*), **AI Observations** (e.g., *"Reported low engagement in afternoon sessions"*), and **Recommendations** (e.g., *"Review afternoon pacing or activity mix"*).
> - Evaluations must account for **contextual factors** such as workload, substitution duties, class size, and subject difficulty.
> - **Final evaluative decisions remain strictly with the Principal.**

---

## 5. Principal / Admin Dashboard

### 5.1 Immediate Post-Login View (Above-the-Fold)
Upon logging in, the Principal sees a clean executive overview:
1. **KPI Summary Cards:**
   - Total Registered Teachers
   - Teachers Present vs. Absent (Today)
   - Late Arrivals (Today)
   - EOD Reports Submitted vs. Pending
   - Overall Daily Activity Completion Rate (%)
2. **Actionable Alerts Panel:**
   - Teachers requiring attention or support (e.g., consecutive absences, repeated classroom challenges, or missing reports).
   - Pending admin reviews.
3. **Visual Analytics:**
   - Attendance & punctuality bar/line chart.
   - Daily, weekly, and monthly performance & submission trend charts.
4. **Teacher Directory & Quick Filter Table:**
   - Searchable list of teachers showing today's status (*Present/Absent*, *Report Submitted/Pending*, *AI Summary Ready*) with one-click drill-down into individual profiles.

---

## 6. AI Report Generation

### 6.1 Daily Report Structure
Triggered automatically upon EOD submission (or in scheduled batches), each AI-generated report includes:
1. **Teacher Information:** Name, ID, assigned grades/subjects, date.
2. **Attendance Summary:** Arrival time, login time, punctuality status.
3. **Activities Performed:** Classes conducted, teaching methods, classroom activities.
4. **Teaching Progress:** Topics covered and assessments/assignments conducted.
5. **Tasks Completed:** Administrative, prep, and additional responsibilities.
6. **Positive Observations:** Strengths, high engagement moments, extra duties handled.
7. **Areas Requiring Improvement:** Constructive gaps or recurring challenges.
8. **AI Recommendations:** Practical, supportive next steps.
9. **Overall Daily Summary:** 2–3 sentence executive takeaway.

### 6.2 Weekly and Monthly Roll-Up Reports
- **Weekly Reports:** Generated every Friday/Saturday by aggregating the week's 5–6 daily logs, highlighting attendance consistency, total classes taught, recurring challenges, and week-over-week trends.
- **Monthly Reports:** Generated at month-end, combining daily/weekly data into a comprehensive performance and workload dossier suitable for academic reviews and management meetings, exportable as PDF or CSV.

---

## 7. Notifications and Reminders

| Trigger | Recipient | Channel | Purpose |
| :--- | :--- | :--- | :--- |
| **Daily Login Reminder** | Teacher | In-app / Email / Push | Sent 15 mins after school start if teacher hasn't logged in. |
| **Pending Activity Log Reminder** | Teacher | In-app / Email | Mid-day or afternoon nudge if draft log is empty. |
| **End-of-Day Submission Reminder** | Teacher | In-app / Email / SMS | Sent 30 mins before EOD cutoff if report is still in *Draft*. |
| **Report Submitted Notification** | Principal / Admin | In-app | Real-time or batched notification when teachers submit EOD reports. |
| **Missing / Incomplete Report Alert** | Principal / Admin | In-app / Email | Sent after EOD cutoff listing teachers who missed submission. |

---

## 8. Technical Architecture

### 8.1 Recommended Technology Stack
| Layer | Selected Technology | Rationale |
| :--- | :--- | :--- |
| **Frontend (FE)** | **React (TypeScript)** + **Tailwind CSS** | Component-driven, fast, responsive UI with strong ecosystem support for dashboards and forms. |
| **Backend (BE)** | **Rust** (e.g., **Axum** or **Actix-web** + **Tokio**) | High performance, memory safety, strong type system, and reliable concurrency for APIs and background AI/notification workers. |
| **Database (DB)** | **PostgreSQL (PSQL)** | ACID-compliant relational integrity for structured logs, plus `JSONB` support for flexible AI report outputs. |
| **DB Access / Migrations** | **SQLx** or **SeaORM** (Rust) | Compile-time checked SQL queries and version-controlled schema migrations. |
| **Authentication** | **JWT (HttpOnly Cookies) + RBAC** + **Argon2** | Native Rust `argon2` and `jsonwebtoken` crates for secure, fast authentication and role enforcement. |
| **AI Integration** | **LLM API (e.g., Gemini API / OpenAI)** via async Rust worker | Non-blocking background report generation with structured JSON output. |
| **Job Queue / Scheduler** | **Redis** (or PostgreSQL-backed queue) + **Tokio cron** | Handles scheduled reminders, EOD AI report generation, and weekly/monthly roll-ups. |
| **Hosting & Deployment** | **Dockerized Rust & React** on Cloud PaaS (Railway / Render / AWS ECS) | Single-binary Rust deployment, managed PostgreSQL, automated SSL/TLS, and CI/CD pipelines. |

### 8.2 System Architecture Overview
- **Client Layer:** Browser-based responsive web app (desktop, tablet, mobile).
- **API Gateway / Backend:** Validates JWTs, enforces RBAC, serves REST endpoints, and enqueues AI/notification jobs.
- **AI & Worker Layer:** Consumes queued EOD submissions, constructs context-aware prompts (with guardrails), stores structured AI reports in PostgreSQL, and dispatches notifications.
- **Data Layer:** Encrypted PostgreSQL database + Redis cache/queue + secure object storage (for exported PDFs).

---

## 9. Database Design

### 9.1 Core Tables & Relationships
| Table | Key Columns | Relationships & Constraints |
| :--- | :--- | :--- |
| `users` | `id (PK)`, `email (Unique)`, `password_hash`, `role`, `is_active`, `created_at` | Base authentication table. `role` ∈ {`TEACHER`, `PRINCIPAL`, `SUPER_ADMIN`}. |
| `teachers` | `id (PK)`, `user_id (FK -> users.id)`, `employee_code (Unique)`, `full_name`, `department`, `assigned_grades` | 1:1 with `users`. |
| `administrators` | `id (PK)`, `user_id (FK -> users.id)`, `full_name`, `designation`, `school_id` | 1:1 with `users`. |
| `attendance_records` | `id (PK)`, `teacher_id (FK)`, `date`, `login_time`, `arrival_time`, `status` | Unique constraint on `(teacher_id, date)`. |
| `daily_activity_logs` | `id (PK)`, `teacher_id (FK)`, `date`, `tasks_completed`, `challenges`, `remarks`, `status (DRAFT/SUBMITTED)`, `submitted_at` | Unique constraint on `(teacher_id, date)`. |
| `teaching_sessions` | `id (PK)`, `activity_log_id (FK)`, `grade_section`, `subject`, `topics_covered`, `teaching_methods`, `engagement_rating`, `assignments` | N:1 with `daily_activity_logs`. |
| `ai_performance_reports` | `id (PK)`, `teacher_id (FK)`, `report_type (DAILY/WEEKLY/MONTHLY)`, `period_start`, `period_end`, `facts_json`, `observations_json`, `recommendations_json`, `summary_text`, `created_at` | N:1 with `teachers`. |
| `notifications` | `id (PK)`, `user_id (FK)`, `type`, `title`, `message`, `is_read`, `created_at` | N:1 with `users`. |
| `audit_logs` | `id (PK)`, `actor_user_id (FK)`, `action`, `target_entity`, `target_id`, `metadata_json`, `timestamp` | Immutable append-only log of all admin/system actions. |

---

## 10. Security and Privacy

- **Authentication & Password Protection:** Passwords hashed using **Argon2id** or **bcrypt**; enforced password complexity; optional 2FA for Principals and Super Admins.
- **Role-Based Access Control (RBAC):** Server-side middleware verifies user role and ownership on every API request. Teachers can never query another teacher's ID.
- **Data Encryption:** TLS 1.3 in transit; AES-256 encryption at rest for database and backups.
- **Audit Trails:** Every administrative action (viewing a report, unlocking a submission, modifying a user role, exporting data) is logged in `audit_logs` with timestamp and IP.
- **Student Data Privacy:** Teachers are instructed not to enter personally identifiable student information (PII) in engagement notes; aggregate class-level observations only.
- **Data Retention & Backups:** Automated daily encrypted backups with 30-day point-in-time recovery; configurable retention policy aligned with school governance.
- **Human Review:** AI outputs are clearly marked as *AI-Assisted Insights* and require Principal review before any formal HR or administrative action.

---

## 11. UI/UX Design Requirements

The interface must be clean, modern, accessible (WCAG 2.1 AA), and intuitive for teachers with varying technical comfort:
- **Teacher Dashboard:** Simple "Today's Checklist" card, quick "Log Class" button, countdown timer to EOD submission, and a "Recent Feedback" panel.
- **Daily Activity Form:** Step-by-step or tabbed layout with auto-save, dropdowns/chips instead of long typing, and mobile-friendly inputs.
- **Attendance Interface:** One-click arrival confirmation with automatic timestamping.
- **Admin Dashboard:** High-contrast KPI cards, interactive charts, and color-coded status badges (*Submitted*, *Pending*, *Needs Attention*).
- **Individual Teacher Profile:** Tabbed view showing *Overview*, *Attendance History*, *Daily Logs*, and *AI Reports*.
- **AI Performance Report Page:** Clean, printable layout with distinct visual sections for *Facts*, *Observations*, and *Recommendations*.
- **Analytics & Reporting Page:** Date-range pickers, grade/subject filters, and one-click PDF/CSV export.

---

## 12. Project Workflow

```mermaid
flowchart TD
    A[Teacher Logs In] --> B[System Records Login Time]
    B --> C[Teacher Confirms Arrival Time]
    C --> D[During Day: Logs Classes, Topics, Engagement & Tasks]
    D --> E{End of Day?}
    E -- No --> D
    E -- Yes --> F[Teacher Clicks 'Submit EOD Report']
    F --> G[System Locks Draft & Records Submission Time]
    G --> H[Background Queue Triggers AI Analysis Engine]
    H --> I[AI Generates Structured Daily Report: Facts, Observations, Recommendations]
    I --> J[Notification Sent to Principal / Admin]
    J --> K[Principal Reviews Dashboard & AI Report]
    K --> L[Principal Adds Feedback / Takes Action]
    L --> M[Teacher Views Feedback on Personal Dashboard]
```

---

## 13. Development Roadmap

| Phase | Focus Area | Key Activities |
| :--- | :--- | :--- |
| **Phase 1** | Requirements & System Design | Finalize SRS, UI/UX wireframes, database schema, and API contracts. |
| **Phase 2** | Authentication & Role Management | Implement user accounts, RBAC, login/logout, password security, and Super Admin settings. |
| **Phase 3** | Teacher Dashboard & Activity Tracking | Build attendance logging, progressive daily activity form, draft auto-save, and EOD submission. |
| **Phase 4** | Admin Dashboard | Build Principal KPIs, teacher directory, attendance/submission tracking, and manual report viewer. |
| **Phase 5** | AI Integration & Report Generation | Integrate LLM pipeline, prompt engineering with ethical guardrails, daily/weekly/monthly report generation. |
| **Phase 6** | Notifications & Analytics | Implement scheduled reminders, in-app/email alerts, trend charts, and PDF/CSV exports. |
| **Phase 7** | Testing, Security & Deployment | End-to-end testing, security/RBAC audit, UAT with pilot teachers, production deployment, and training. |

---

## 14. Deliverables, Success Criteria, Assumptions & Future Scope

### 14.1 Expected Deliverables
1. Approved SRS & System Architecture Document.
2. UI/UX Design Prototype.
3. Production-ready Web Application (Teacher Portal, Principal Dashboard, Super Admin Panel).
4. AI Analysis & Reporting Engine.
5. User Manuals (Teacher Guide & Principal Guide) and Admin Training.

### 14.2 Key Success Criteria
- ≥ 95% daily EOD report submission rate within the first month of adoption.
- Average teacher daily logging time under 5–7 minutes.
- Principal able to review school-wide daily status in under 3 minutes.
- Zero unauthorized data access incidents.

### 14.3 Assumptions & Limitations
- **Assumptions:** Teachers have access to a smartphone, tablet, or computer with internet connectivity; school management defines clear EOD submission windows.
- **Limitations:** AI insights depend on the quality and honesty of teacher-entered data; the system does not replace formal classroom observations by the Principal.

### 14.4 Future Scope
- Integration with biometric/RFID attendance hardware.
- Native mobile apps (iOS/Android) with offline draft support.
- Timetable & Student Information System (SIS) integration.
- Multi-branch / multi-school district management dashboard.
- Parent-teacher communication summary exports.

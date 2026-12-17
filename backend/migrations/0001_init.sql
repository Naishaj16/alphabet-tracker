-- Initial PostgreSQL schema for Alphabet Tracker
CREATE EXTENSION IF NOT EXISTS btree_gist;

CREATE TYPE staff_role AS ENUM ('staff', 'manager', 'admin');
CREATE TYPE audit_action AS ENUM ('create', 'update', 'delete');

CREATE TABLE staff (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    employee_id TEXT NOT NULL UNIQUE,
    email TEXT NOT NULL UNIQUE,
    google_sub TEXT UNIQUE,
    name TEXT NOT NULL,
    role staff_role NOT NULL DEFAULT 'staff',
    manager_id UUID REFERENCES staff(id) ON DELETE SET NULL,
    expected_daily_minutes INT NOT NULL DEFAULT 480,
    is_active BOOLEAN NOT NULL DEFAULT TRUE,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX idx_staff_manager_id ON staff(manager_id);

CREATE TABLE sessions (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    staff_id UUID NOT NULL REFERENCES staff(id) ON DELETE CASCADE,
    token_hash TEXT NOT NULL UNIQUE,
    expires_at TIMESTAMPTZ NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX idx_sessions_expires_at ON sessions(expires_at);

CREATE TABLE categories (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    name TEXT NOT NULL UNIQUE,
    archived_at TIMESTAMPTZ
);

CREATE TABLE time_blocks (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    staff_id UUID NOT NULL REFERENCES staff(id) ON DELETE CASCADE,
    work_date DATE NOT NULL,
    start_at TIMESTAMPTZ NOT NULL,
    end_at TIMESTAMPTZ NOT NULL,
    activity TEXT NOT NULL,
    category_id UUID NOT NULL REFERENCES categories(id),
    edited_after_cutoff BOOLEAN NOT NULL DEFAULT FALSE,
    snapshot_manager_id UUID REFERENCES staff(id) ON DELETE SET NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    CONSTRAINT chk_time_blocks_end_after_start CHECK (end_at > start_at),
    CONSTRAINT chk_time_blocks_max_24h CHECK (end_at - start_at <= INTERVAL '24 hours'),
    CONSTRAINT excl_time_blocks_no_overlap EXCLUDE USING gist (
        staff_id WITH =,
        tstzrange(start_at, end_at, '[)') WITH &&
    )
);

CREATE INDEX idx_time_blocks_staff_work_date ON time_blocks(staff_id, work_date);
CREATE INDEX idx_time_blocks_snapshot_mgr_work_date ON time_blocks(snapshot_manager_id, work_date);

CREATE TABLE time_block_audit_logs (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    time_block_id UUID NOT NULL,
    actor_id UUID NOT NULL REFERENCES staff(id),
    action audit_action NOT NULL,
    old_payload JSONB,
    new_payload JSONB,
    cutoff_decision TEXT NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX idx_audit_logs_time_block_id ON time_block_audit_logs(time_block_id);
CREATE INDEX idx_audit_logs_created_at ON time_block_audit_logs(created_at);

CREATE TABLE support_tickets (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    reporter_id UUID NOT NULL REFERENCES staff(id),
    route TEXT NOT NULL,
    description TEXT NOT NULL,
    actions_json JSONB NOT NULL DEFAULT '[]'::jsonb,
    network_json JSONB NOT NULL DEFAULT '[]'::jsonb,
    console_json JSONB NOT NULL DEFAULT '[]'::jsonb,
    screenshots JSONB NOT NULL DEFAULT '[]'::jsonb,
    status TEXT NOT NULL DEFAULT 'open',
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

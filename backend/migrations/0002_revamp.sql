-- Revamp migration: replace categories with projects, add tasks, saved_views, and tags on time_blocks

CREATE TABLE projects (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    name TEXT NOT NULL UNIQUE,
    color TEXT NOT NULL DEFAULT '#b8338a',
    archived_at TIMESTAMPTZ,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

-- Migrate any existing categories into projects
INSERT INTO projects (id, name, archived_at)
SELECT id, name, archived_at FROM categories
ON CONFLICT (name) DO NOTHING;

CREATE TABLE tasks (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    project_id UUID NOT NULL REFERENCES projects(id) ON DELETE CASCADE,
    title TEXT NOT NULL,
    assignee_id UUID REFERENCES staff(id) ON DELETE SET NULL,
    status TEXT NOT NULL DEFAULT 'todo',       -- 'todo' | 'in_progress' | 'done'
    priority TEXT NOT NULL DEFAULT 'medium',   -- 'low' | 'medium' | 'high'
    due_date DATE,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX idx_tasks_project_id ON tasks(project_id);
CREATE INDEX idx_tasks_assignee_id ON tasks(assignee_id);

CREATE TABLE saved_views (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    staff_id UUID NOT NULL REFERENCES staff(id) ON DELETE CASCADE,
    scope TEXT NOT NULL, -- 'calendar' | 'tasks' | 'projects' | 'reports'
    name TEXT NOT NULL,
    query_state JSONB NOT NULL DEFAULT '{}'::jsonb,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX idx_saved_views_staff_scope ON saved_views(staff_id, scope);

-- Update time_blocks: replace category_id with project_id, add task_id and tags
ALTER TABLE time_blocks ADD COLUMN project_id UUID REFERENCES projects(id);
UPDATE time_blocks SET project_id = category_id WHERE project_id IS NULL;
ALTER TABLE time_blocks ALTER COLUMN project_id SET NOT NULL;
ALTER TABLE time_blocks DROP COLUMN category_id;

ALTER TABLE time_blocks ADD COLUMN task_id UUID REFERENCES tasks(id) ON DELETE SET NULL;
ALTER TABLE time_blocks ADD COLUMN tags TEXT[] NOT NULL DEFAULT '{}';

DROP TABLE IF EXISTS categories;

CREATE TABLE event_triggers (
    id TEXT PRIMARY KEY NOT NULL,
    project_id TEXT,
    name TEXT NOT NULL,
    event_kind TEXT NOT NULL,
    stage_filter TEXT,
    action_kind TEXT NOT NULL,
    action_payload TEXT,
    enabled INTEGER NOT NULL,
    created_at_unix_ms INTEGER NOT NULL,
    updated_at_unix_ms INTEGER NOT NULL
);
CREATE TABLE scheduled_routines (
    id TEXT PRIMARY KEY NOT NULL,
    project_id TEXT,
    name TEXT NOT NULL,
    cron_expression TEXT NOT NULL,
    action_kind TEXT NOT NULL,
    action_payload TEXT,
    enabled INTEGER NOT NULL,
    last_run_at_unix_ms INTEGER,
    next_run_at_unix_ms INTEGER,
    created_at_unix_ms INTEGER NOT NULL,
    updated_at_unix_ms INTEGER NOT NULL
);
CREATE TABLE automation_runs (
    id TEXT PRIMARY KEY NOT NULL,
    source_kind TEXT NOT NULL,
    source_id TEXT NOT NULL,
    source_name TEXT NOT NULL,
    project_id TEXT,
    action_kind TEXT NOT NULL,
    status TEXT NOT NULL,
    summary TEXT NOT NULL,
    duration_ms INTEGER NOT NULL,
    started_at_unix_ms INTEGER NOT NULL,
    finished_at_unix_ms INTEGER NOT NULL
);
CREATE INDEX idx_automation_runs_started
    ON automation_runs (started_at_unix_ms DESC);

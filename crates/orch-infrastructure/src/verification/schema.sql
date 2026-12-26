CREATE TABLE verification_runs (
    run_id TEXT PRIMARY KEY NOT NULL,
    project_id TEXT NOT NULL,
    card_id TEXT NOT NULL,
    gate_id TEXT NOT NULL,
    stage TEXT NOT NULL,
    outcome TEXT NOT NULL,
    attempts_json TEXT NOT NULL,
    started_at_unix_ms INTEGER NOT NULL,
    finished_at_unix_ms INTEGER NOT NULL
);

CREATE TABLE verification_gates (
    id TEXT PRIMARY KEY NOT NULL,
    project_id TEXT NOT NULL,
    stage TEXT NOT NULL,
    name TEXT NOT NULL,
    command TEXT NOT NULL,
    max_attempts INTEGER NOT NULL,
    no_progress_window INTEGER NOT NULL,
    timeout_secs INTEGER NOT NULL,
    enabled INTEGER NOT NULL,
    blocking INTEGER NOT NULL,
    rubric_json TEXT NOT NULL
);

CREATE TABLE stage_hooks (
    id TEXT PRIMARY KEY NOT NULL,
    project_id TEXT,
    stage TEXT NOT NULL,
    timing TEXT NOT NULL,
    name TEXT NOT NULL,
    command TEXT NOT NULL,
    timeout_secs INTEGER NOT NULL,
    fail_closed INTEGER NOT NULL,
    enabled INTEGER NOT NULL
);

CREATE TABLE stage_hook_executions (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    project_id TEXT NOT NULL,
    hook_id TEXT NOT NULL,
    card_id TEXT NOT NULL,
    stage TEXT NOT NULL,
    timing TEXT NOT NULL,
    exit_code INTEGER NOT NULL,
    stdout_excerpt TEXT NOT NULL,
    stderr_excerpt TEXT NOT NULL,
    duration_ms INTEGER NOT NULL,
    succeeded INTEGER NOT NULL,
    executed_at_unix_ms INTEGER NOT NULL
);

CREATE TABLE session_checkpoints (
    id TEXT PRIMARY KEY NOT NULL,
    session_id TEXT NOT NULL,
    turn_index INTEGER NOT NULL,
    label TEXT NOT NULL,
    git_tree_sha TEXT,
    changed_files_json TEXT NOT NULL,
    created_at_unix_ms INTEGER NOT NULL
);
CREATE INDEX idx_session_checkpoints_session
    ON session_checkpoints(session_id);
CREATE TABLE side_chat_messages (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    session_id TEXT NOT NULL,
    role TEXT NOT NULL,
    content TEXT NOT NULL,
    created_at_unix_ms INTEGER NOT NULL
);
CREATE INDEX idx_side_chat_session ON side_chat_messages(session_id);
CREATE TABLE session_behavior (
    session_id TEXT PRIMARY KEY NOT NULL,
    quiet_after_secs INTEGER NOT NULL,
    stop_grace_secs INTEGER NOT NULL,
    input_mode TEXT NOT NULL
);

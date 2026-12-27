CREATE TABLE agent_runs (
    id TEXT PRIMARY KEY NOT NULL,
    project_id TEXT NOT NULL,
    card_id TEXT NOT NULL,
    started_at_unix_ms INTEGER NOT NULL,
    summary TEXT NOT NULL,
    body TEXT NOT NULL
);
CREATE INDEX agent_runs_of_card ON agent_runs (project_id, card_id, started_at_unix_ms);

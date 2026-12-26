CREATE TABLE journal_entries (
    id TEXT PRIMARY KEY NOT NULL,
    source TEXT NOT NULL,
    actor_kind TEXT NOT NULL,
    actor_name TEXT NOT NULL,
    command_or_title TEXT NOT NULL,
    working_directory TEXT NOT NULL,
    git_branch TEXT,
    cli_provider TEXT,
    scope TEXT,
    project_id TEXT,
    card_id TEXT,
    terminal_id TEXT,
    agent_profile_id TEXT,
    stage TEXT,
    status TEXT NOT NULL,
    exit_code INTEGER,
    duration_ms INTEGER,
    cost_usd REAL,
    cost_usd_micros INTEGER,
    input_tokens INTEGER,
    output_tokens INTEGER,
    cache_read_tokens INTEGER,
    output_summary TEXT,
    created_at_unix_ms INTEGER NOT NULL
);
CREATE INDEX journal_entries_created_at ON journal_entries(created_at_unix_ms);
CREATE INDEX journal_entries_project_id ON journal_entries(project_id);
CREATE INDEX journal_entries_card_id ON journal_entries(card_id);
CREATE INDEX journal_entries_agent_profile_id ON journal_entries(agent_profile_id);
CREATE INDEX journal_entries_stage ON journal_entries(stage);

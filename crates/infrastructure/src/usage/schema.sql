-- What was consumed: a row for each run of the app, and one for each hour of a session that was
-- read from a CLI.
CREATE TABLE usage_records (
    id TEXT PRIMARY KEY NOT NULL,
    source TEXT NOT NULL,
    provider TEXT NOT NULL,
    model TEXT,
    project_id TEXT,
    owner TEXT,
    stage TEXT,
    folder TEXT,
    -- Of the run or of the session.
    began_at_unix_ms INTEGER NOT NULL,
    at_unix_ms INTEGER NOT NULL,
    -- Whether a program started the session, as this app does.
    by_program INTEGER NOT NULL DEFAULT 0,
    input INTEGER,
    cached INTEGER,
    written INTEGER,
    written_long INTEGER,
    output INTEGER,
    cost_usd REAL,
    is_final INTEGER NOT NULL DEFAULT 1
);
CREATE INDEX usage_records_at ON usage_records (at_unix_ms);
CREATE INDEX usage_records_began ON usage_records (source, provider, began_at_unix_ms);

-- Until where each file of a CLI was read.
CREATE TABLE usage_history_files (
    path TEXT PRIMARY KEY NOT NULL,
    read_until INTEGER NOT NULL,
    state TEXT NOT NULL
);
-- Answers that were counted, by a hash of their name: the CLIs write the same one many times.
CREATE TABLE usage_answers (
    hash INTEGER PRIMARY KEY NOT NULL,
    output INTEGER NOT NULL,
    at_unix_ms INTEGER NOT NULL
);

-- What a run consumed, once it ends. One that failed before the agent answered consumed nothing.
CREATE VIEW ended_runs_usage AS
SELECT
    id,
    json_extract(summary, '$.provider') AS provider,
    json_extract(summary, '$.model') AS model,
    project_id,
    owner,
    json_extract(summary, '$.stage') AS stage,
    started_at_unix_ms AS began_at_unix_ms,
    coalesce(json_extract(summary, '$.finished_at'), started_at_unix_ms) AS at_unix_ms,
    json_extract(summary, '$.usage.input_tokens') AS input,
    json_extract(summary, '$.usage.cached_input_tokens') AS cached,
    -- The only one that counts the reasoning apart.
    json_extract(summary, '$.usage.output_tokens') + CASE json_extract(summary, '$.provider')
        WHEN 'opencode' THEN coalesce(json_extract(summary, '$.usage.reasoning_tokens'), 0)
        ELSE 0
    END AS output,
    json_extract(summary, '$.usage.cost_usd') AS cost_usd,
    json_extract(summary, '$.usage.is_final') AS is_final
FROM agent_runs
WHERE keeper IS NULL AND NOT (
    json_extract(summary, '$.status') = 'failed'
    AND json_extract(summary, '$.usage.output_tokens') IS NULL
);

INSERT INTO usage_records (id, source, provider, model, project_id, owner, stage, began_at_unix_ms,
    at_unix_ms, input, cached, output, cost_usd, is_final)
SELECT id, 'app', provider, model, project_id, owner, stage, began_at_unix_ms, at_unix_ms, input,
    cached, output, cost_usd, is_final
FROM ended_runs_usage;

CREATE TRIGGER usage_of_a_new_run AFTER INSERT ON agent_runs WHEN new.keeper IS NULL
BEGIN
    DELETE FROM usage_records WHERE id = new.id;
    INSERT INTO usage_records (id, source, provider, model, project_id, owner, stage,
        began_at_unix_ms, at_unix_ms, input, cached, output, cost_usd, is_final)
    SELECT id, 'app', provider, model, project_id, owner, stage, began_at_unix_ms, at_unix_ms,
        input, cached, output, cost_usd, is_final
    FROM ended_runs_usage WHERE id = new.id;
END;
CREATE TRIGGER usage_of_a_run AFTER UPDATE ON agent_runs WHEN new.keeper IS NULL
BEGIN
    DELETE FROM usage_records WHERE id = new.id;
    INSERT INTO usage_records (id, source, provider, model, project_id, owner, stage,
        began_at_unix_ms, at_unix_ms, input, cached, output, cost_usd, is_final)
    SELECT id, 'app', provider, model, project_id, owner, stage, began_at_unix_ms, at_unix_ms,
        input, cached, output, cost_usd, is_final
    FROM ended_runs_usage WHERE id = new.id;
END;

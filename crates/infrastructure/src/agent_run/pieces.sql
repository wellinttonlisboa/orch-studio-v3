-- A run that happens is saved every few seconds: only what changed is written again.
CREATE TABLE agent_run_items (
    run_id TEXT NOT NULL REFERENCES agent_runs (id) ON DELETE CASCADE,
    place INTEGER NOT NULL,
    body TEXT NOT NULL,
    PRIMARY KEY (run_id, place)
);
CREATE TABLE agent_run_raw (
    run_id TEXT NOT NULL REFERENCES agent_runs (id) ON DELETE CASCADE,
    -- Bytes that came before this piece.
    start INTEGER NOT NULL,
    text TEXT NOT NULL,
    PRIMARY KEY (run_id, start)
);
INSERT INTO agent_run_items (run_id, place, body)
    SELECT run.id, item.key, item.value
    FROM (SELECT id, body FROM agent_runs WHERE json_valid(body)) AS run,
        json_each(run.body, '$.items') AS item;
INSERT INTO agent_run_raw (run_id, start, text)
    SELECT id, 0, json_extract(body, '$.raw') FROM agent_runs
    WHERE json_valid(body) AND json_extract(body, '$.raw') <> '';
UPDATE agent_runs SET body = json_remove(body, '$.items', '$.raw') WHERE json_valid(body);

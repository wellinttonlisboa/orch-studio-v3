-- What agents learned and waits for a person.
CREATE TABLE memory_proposals (
    project_id TEXT NOT NULL,
    id TEXT NOT NULL,
    kind TEXT NOT NULL,
    text TEXT NOT NULL,
    origin TEXT NOT NULL,
    replaces TEXT,
    created_at_unix_ms INTEGER NOT NULL,
    PRIMARY KEY (project_id, id)
);

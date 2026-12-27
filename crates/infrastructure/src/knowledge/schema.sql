-- Cards and conversations whose agents were reminded of a memory.
CREATE TABLE memory_uses (
    project_id TEXT NOT NULL,
    memory_id TEXT NOT NULL,
    owner TEXT NOT NULL,
    times INTEGER NOT NULL,
    last_at_unix_ms INTEGER NOT NULL,
    PRIMARY KEY (project_id, memory_id, owner)
);

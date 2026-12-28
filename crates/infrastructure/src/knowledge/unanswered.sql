-- What agents looked for and the project does not say.
CREATE TABLE unanswered_searches (
    project_id TEXT NOT NULL,
    -- The text without capitals.
    words TEXT NOT NULL,
    text TEXT NOT NULL,
    owner TEXT NOT NULL,
    times INTEGER NOT NULL,
    last_at_unix_ms INTEGER NOT NULL,
    PRIMARY KEY (project_id, words)
);

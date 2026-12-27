-- Commands of the repository of a project that a person let run on this computer.
CREATE TABLE trusted_commands (
    project_id TEXT NOT NULL,
    hash BLOB NOT NULL,
    PRIMARY KEY (project_id, hash)
) WITHOUT ROWID;

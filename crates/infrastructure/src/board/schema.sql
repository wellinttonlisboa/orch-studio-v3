CREATE TABLE label_groups (
    id TEXT PRIMARY KEY NOT NULL,
    name TEXT NOT NULL,
    project_id TEXT,
    ordinal INTEGER NOT NULL,
    labels_json TEXT NOT NULL
);

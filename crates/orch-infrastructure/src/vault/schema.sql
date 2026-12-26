CREATE TABLE vault_secret_metadata (
    scope_kind TEXT NOT NULL,
    project_id TEXT NOT NULL DEFAULT '',
    secret_key TEXT NOT NULL,
    label TEXT NOT NULL,
    description TEXT,
    allowed_slugs_json TEXT NOT NULL,
    created_at_unix_ms INTEGER NOT NULL,
    updated_at_unix_ms INTEGER NOT NULL,
    PRIMARY KEY (scope_kind, project_id, secret_key)
);

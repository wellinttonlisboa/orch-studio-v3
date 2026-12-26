CREATE TABLE agent_profiles (
    id TEXT PRIMARY KEY NOT NULL,
    slug TEXT NOT NULL UNIQUE,
    name TEXT NOT NULL,
    role TEXT NOT NULL,
    provider_id TEXT NOT NULL,
    model_id TEXT NOT NULL,
    reasoning_effort TEXT NOT NULL,
    permission_ceiling TEXT NOT NULL,
    stage_bindings_json TEXT NOT NULL,
    skill_ids_json TEXT NOT NULL,
    allowed_mcp_servers_json TEXT NOT NULL,
    system_instructions TEXT,
    is_builtin INTEGER NOT NULL
);

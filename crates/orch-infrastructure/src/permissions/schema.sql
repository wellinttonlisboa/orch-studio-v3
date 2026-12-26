CREATE TABLE interactive_approvals (
    id TEXT PRIMARY KEY NOT NULL,
    project_id TEXT,
    agent_profile_slug TEXT NOT NULL,
    stage TEXT NOT NULL,
    action_kind TEXT NOT NULL,
    target TEXT NOT NULL,
    command_or_detail TEXT,
    risk_rationale TEXT NOT NULL,
    permission_ceiling_mode TEXT NOT NULL,
    status TEXT NOT NULL,
    session_grant_active INTEGER NOT NULL,
    decided_by TEXT,
    decision_rationale TEXT,
    created_at_unix_ms INTEGER NOT NULL,
    updated_at_unix_ms INTEGER NOT NULL
);
CREATE INDEX idx_interactive_approvals_status
    ON interactive_approvals(status);
CREATE INDEX idx_interactive_approvals_project
    ON interactive_approvals(project_id);

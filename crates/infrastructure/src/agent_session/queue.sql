-- Messages that a person wrote while the agent worked.
CREATE TABLE queued_messages (
    id TEXT PRIMARY KEY NOT NULL,
    project_id TEXT NOT NULL,
    session_id TEXT NOT NULL,
    place INTEGER NOT NULL,
    provider TEXT NOT NULL,
    permission TEXT NOT NULL,
    content TEXT NOT NULL
);
CREATE INDEX queued_messages_of_session ON queued_messages (session_id, place);
CREATE INDEX queued_messages_of_project ON queued_messages (project_id);

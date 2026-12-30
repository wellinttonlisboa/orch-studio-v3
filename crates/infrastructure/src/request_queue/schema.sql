CREATE TABLE request_queue (
    id TEXT PRIMARY KEY NOT NULL,
    project_id TEXT NOT NULL,
    work_type TEXT NOT NULL,
    provider_slug TEXT NOT NULL,
    prompt TEXT NOT NULL,
    queued_at_unix_ms INTEGER NOT NULL
);
CREATE INDEX idx_request_queue_queued_at ON request_queue(queued_at_unix_ms);

ALTER TABLE request_queue ADD COLUMN model_id TEXT;
ALTER TABLE request_queue ADD COLUMN reasoning_effort TEXT;
ALTER TABLE request_queue ADD COLUMN permission_ceiling TEXT NOT NULL DEFAULT 'approval_required';
ALTER TABLE request_queue ADD COLUMN attachments_json TEXT NOT NULL DEFAULT '[]';
ALTER TABLE request_queue ADD COLUMN status TEXT NOT NULL DEFAULT 'waiting';
ALTER TABLE request_queue ADD COLUMN failure_code TEXT;
ALTER TABLE request_queue ADD COLUMN failure_subject TEXT;

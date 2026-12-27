-- What the housekeeping looks for: rows by their age.
CREATE INDEX stage_hook_executions_executed_at ON stage_hook_executions (executed_at_unix_ms);

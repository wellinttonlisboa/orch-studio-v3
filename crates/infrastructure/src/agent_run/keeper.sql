-- Which app a run is happening in, until it ends.
ALTER TABLE agent_runs ADD COLUMN keeper TEXT;
CREATE INDEX agent_runs_happening ON agent_runs (keeper) WHERE keeper IS NOT NULL;

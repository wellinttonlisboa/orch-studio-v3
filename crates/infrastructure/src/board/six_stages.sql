-- Nine stages became six: the test design went to the plan, the prompts to the tasks, and the verdict
-- to the review.
CREATE TEMP TABLE renamed_stages (before TEXT PRIMARY KEY NOT NULL, now TEXT NOT NULL);
INSERT INTO renamed_stages VALUES
    ('analysis', 'plan'),
    ('test_design', 'plan'),
    ('prompts', 'tasks'),
    ('verdict', 'review');

UPDATE journal_entries SET stage = (SELECT now FROM renamed_stages WHERE before = stage)
    WHERE stage IN (SELECT before FROM renamed_stages);
UPDATE verification_runs SET stage = (SELECT now FROM renamed_stages WHERE before = stage)
    WHERE stage IN (SELECT before FROM renamed_stages);
UPDATE verification_gates SET stage = (SELECT now FROM renamed_stages WHERE before = stage)
    WHERE stage IN (SELECT before FROM renamed_stages);
UPDATE interactive_approvals SET stage = (SELECT now FROM renamed_stages WHERE before = stage)
    WHERE stage IN (SELECT before FROM renamed_stages);
UPDATE stage_hooks SET stage = (SELECT now FROM renamed_stages WHERE before = stage)
    WHERE stage IN (SELECT before FROM renamed_stages);
UPDATE stage_hook_executions SET stage = (SELECT now FROM renamed_stages WHERE before = stage)
    WHERE stage IN (SELECT before FROM renamed_stages);
UPDATE event_triggers SET stage_filter = (SELECT now FROM renamed_stages WHERE before = stage_filter)
    WHERE stage_filter IN (SELECT before FROM renamed_stages);
-- What was consumed does not change with the name, so nothing counts it again.
DROP TRIGGER usage_of_a_run;
UPDATE agent_runs SET summary = json_set(summary, '$.stage', (
        SELECT now FROM renamed_stages WHERE before = json_extract(summary, '$.stage')
    ))
    WHERE CASE WHEN json_valid(summary) THEN json_extract(summary, '$.stage') END
        IN (SELECT before FROM renamed_stages);
CREATE TRIGGER usage_of_a_run AFTER UPDATE ON agent_runs WHEN new.keeper IS NULL
BEGIN
    DELETE FROM usage_records WHERE id = new.id;
    INSERT INTO usage_records (id, source, provider, model, project_id, owner, stage,
        began_at_unix_ms, at_unix_ms, input, cached, output, cost_usd, is_final)
    SELECT id, 'app', provider, model, project_id, owner, stage, began_at_unix_ms, at_unix_ms,
        input, cached, output, cost_usd, is_final
    FROM ended_runs_usage WHERE id = new.id;
END;
UPDATE usage_records SET stage = (SELECT now FROM renamed_stages WHERE before = stage)
    WHERE stage IN (SELECT before FROM renamed_stages);
UPDATE agent_profiles SET stage_bindings_json = replace(replace(replace(replace(stage_bindings_json,
    '"analysis"', '"plan"'), '"test_design"', '"plan"'), '"prompts"', '"tasks"'),
    '"verdict"', '"review"');
UPDATE journal_entries SET command_or_title = replace(replace(replace(replace(command_or_title,
    '"stage":"analysis"', '"stage":"plan"'), '"stage":"test_design"', '"stage":"plan"'),
    '"stage":"prompts"', '"stage":"tasks"'), '"stage":"verdict"', '"stage":"review"')
    WHERE command_or_title LIKE '{"message":%';
DROP TABLE renamed_stages;

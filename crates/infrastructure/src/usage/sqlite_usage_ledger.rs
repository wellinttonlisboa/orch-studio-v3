//! [`SqliteUsageLedger`].

use application::shared::ports::PortError;
use application::usage::ports::{LedgerEntry, UsageLedger, WorkFolder};
use async_trait::async_trait;
use domain::{AgentRunOwner, CardStage, ProjectId, TokenCounts, UsageRecord, UsageWork};
use rusqlite::Row;

use crate::shared::database::Database;

/// Two clocks look at the beginning of a session: the one of the app and the one of the CLI.
const SAME_MOMENT_MS: i64 = 2_000;

/// What a CLI kept of a run of this app is already there as the run, or will be when it ends.
const RECORDS: &str = "
SELECT source, provider, model, project_id, owner, stage, folder, at_unix_ms, input, cached, written,
    written_long, output, is_final,
    -- What the account counted while a run worked is the cost of the run. Of two runs at the same
    -- time, it is of the one that began last.
    coalesce(cost_usd, CASE WHEN source = 'app' THEN (
        SELECT sum(counted.cost_usd) FROM usage_records AS counted
        WHERE counted.source = 'account' AND counted.by_program = 1
        AND counted.provider = record.provider
        AND counted.at_unix_ms BETWEEN record.began_at_unix_ms - ?2 AND record.at_unix_ms + ?2
        AND record.id = (SELECT run.id FROM usage_records AS run
            WHERE run.source = 'app' AND run.provider = counted.provider
            AND run.began_at_unix_ms <= counted.at_unix_ms + ?2
            AND run.at_unix_ms >= counted.at_unix_ms - ?2
            ORDER BY run.began_at_unix_ms DESC LIMIT 1)) END) AS cost_usd
FROM usage_records AS record
WHERE at_unix_ms >= ?1 AND NOT (by_program = 1 AND (
    EXISTS (SELECT 1 FROM usage_records AS run
        WHERE run.source = 'app' AND run.provider = record.provider
        AND run.began_at_unix_ms <= record.began_at_unix_ms + ?2
        AND run.at_unix_ms >= record.began_at_unix_ms - ?2)
    OR EXISTS (SELECT 1 FROM agent_runs AS run
        WHERE run.keeper IS NOT NULL
        AND json_extract(run.summary, '$.provider') = record.provider
        AND run.started_at_unix_ms <= record.began_at_unix_ms + ?2)))
ORDER BY at_unix_ms";

/// Reads what the database keeps by itself of each run, and what was read from the CLIs.
pub struct SqliteUsageLedger {
    database: Database,
}

impl SqliteUsageLedger {
    /// Uses the database of the app.
    #[must_use]
    pub const fn new(database: Database) -> Self {
        Self { database }
    }
}

#[async_trait]
impl UsageLedger for SqliteUsageLedger {
    async fn since(&self, unix_ms: u64) -> Result<Vec<LedgerEntry>, PortError> {
        let since = i64::try_from(unix_ms).unwrap_or(i64::MAX);
        self.database
            .run(move |conn| {
                conn.prepare(RECORDS)
                    .and_then(|mut found| {
                        found.query_map([since, SAME_MOMENT_MS], entry)?.collect()
                    })
                    .map_err(|e| PortError::Repository(format!("usage: {e}")))
            })
            .await
    }
}

fn entry(row: &Row<'_>) -> rusqlite::Result<LedgerEntry> {
    let count = |name: &str| row.get::<_, Option<u64>>(name);
    let (input, output) = (count("input")?, count("output")?);
    let tokens = TokenCounts {
        input: input.unwrap_or_default(),
        cached: count("cached")?.unwrap_or_default(),
        written: count("written")?.unwrap_or_default(),
        written_long: count("written_long")?.unwrap_or_default(),
        output: output.unwrap_or_default(),
    };
    let stage = row.get::<_, Option<String>>("stage")?;
    let owner = row.get::<_, Option<String>>("owner")?;
    let source = row.get::<_, String>("source")?;
    let project = row.get::<_, Option<String>>("project_id")?;
    Ok(LedgerEntry {
        record: UsageRecord {
            at_unix_ms: row.get("at_unix_ms")?,
            provider: row.get("provider")?,
            model: row.get("model")?,
            project_id: project.and_then(|id| ProjectId::new(id).ok()),
            work: match owner.as_deref().and_then(AgentRunOwner::from_key) {
                Some(AgentRunOwner::Card(card)) => {
                    UsageWork::Card(card, stage.as_deref().and_then(CardStage::from_str_token))
                }
                Some(AgentRunOwner::Conversation(id)) => UsageWork::Conversation(id),
                None => UsageWork::Outside,
            },
            tokens: (input.is_some() || output.is_some()).then_some(tokens),
            told_cost_usd: row.get("cost_usd")?,
            is_final: row.get("is_final")?,
        },
        folder: row.get::<_, Option<String>>("folder")?.map(|own| {
            if source == "account" { WorkFolder::Flattened(own) } else { WorkFolder::Path(own) }
        }),
    })
}

//! Journal telemetry aggregation queries (SQLite).

use application::journal::ports::JournalTelemetryFilter;
use application::shared::ports::PortError;
use domain::{JournalTelemetryBucket, JournalTelemetrySummary};
use rusqlite::{Connection, Row, params};

use crate::shared::database::Database;

pub(super) fn summarize_blocking(
    database: &Database,
    filter: &JournalTelemetryFilter,
) -> Result<JournalTelemetrySummary, PortError> {
    let conn = database.open()?;
    let after = filter.created_after_unix_ms();
    let by_agent = aggregate_dimension(
        &conn,
        "agent_profile_id",
        after,
        filter.project_id.as_deref(),
        filter.agent_profile_id.as_deref(),
        filter.stage.as_deref(),
    )?;
    let by_stage = aggregate_dimension(
        &conn,
        "stage",
        after,
        filter.project_id.as_deref(),
        filter.agent_profile_id.as_deref(),
        filter.stage.as_deref(),
    )?;
    Ok(JournalTelemetrySummary::new(filter.window, by_agent, by_stage))
}

fn aggregate_dimension(
    conn: &Connection,
    column: &str,
    after_ms: i64,
    project_id: Option<&str>,
    agent_profile_id: Option<&str>,
    stage: Option<&str>,
) -> Result<Vec<JournalTelemetryBucket>, PortError> {
    let sql = format!(
        "
        SELECT
            {column} AS bucket_key,
            COUNT(*) AS run_count,
            SUM(CASE WHEN status = 'success' THEN 1 ELSE 0 END) AS success_count,
            COALESCE(SUM(COALESCE(duration_ms, 0)), 0) AS total_duration,
            COALESCE(SUM(COALESCE(input_tokens, 0)), 0) AS input_tokens,
            COALESCE(SUM(COALESCE(output_tokens, 0)), 0) AS output_tokens,
            COALESCE(
                SUM(COALESCE(cost_usd_micros, CAST(ROUND(cost_usd * 1000000) AS INTEGER), 0)),
                0
            ) AS cost_micros
        FROM journal_entries
        WHERE created_at_unix_ms >= ?1
          AND {column} IS NOT NULL
          AND (?2 IS NULL OR project_id = ?2)
          AND (?3 IS NULL OR agent_profile_id = ?3)
          AND (?4 IS NULL OR stage = ?4)
        GROUP BY {column}
        ORDER BY bucket_key
        "
    );
    let mut stmt = conn
        .prepare(&sql)
        .map_err(|e| PortError::Repository(format!("prepare telemetry {column}: {e}")))?;
    let mut rows = stmt
        .query(params![after_ms, project_id, agent_profile_id, stage])
        .map_err(|e| PortError::Repository(format!("query telemetry {column}: {e}")))?;
    let mut buckets = Vec::new();
    while let Some(row) = rows.next().map_err(|e| PortError::Repository(format!("fetch: {e}")))? {
        buckets.push(row_to_bucket(row)?);
    }
    Ok(buckets)
}

fn row_to_bucket(row: &Row<'_>) -> Result<JournalTelemetryBucket, PortError> {
    let key: String = row.get(0).map_err(|e| row_err("bucket_key", e))?;
    let run_count: i64 = row.get(1).map_err(|e| row_err("run_count", e))?;
    let success_count: i64 = row.get(2).map_err(|e| row_err("success_count", e))?;
    let total_duration: i64 = row.get(3).map_err(|e| row_err("total_duration", e))?;
    let input_tokens: i64 = row.get(4).map_err(|e| row_err("input_tokens", e))?;
    let output_tokens: i64 = row.get(5).map_err(|e| row_err("output_tokens", e))?;
    let cost_micros: i64 = row.get(6).map_err(|e| row_err("cost_micros", e))?;
    Ok(JournalTelemetryBucket::new(
        key,
        i64_to_u64(run_count)?,
        i64_to_u64(success_count)?,
        i64_to_u64(total_duration.max(0))?,
        i64_to_u64(input_tokens.max(0))?,
        i64_to_u64(output_tokens.max(0))?,
        i64_to_u64(cost_micros.max(0))?,
    ))
}

fn i64_to_u64(value: i64) -> Result<u64, PortError> {
    u64::try_from(value).map_err(|e| PortError::Repository(e.to_string()))
}

fn row_err(column: &str, err: rusqlite::Error) -> PortError {
    PortError::Repository(format!("row {column}: {err}"))
}

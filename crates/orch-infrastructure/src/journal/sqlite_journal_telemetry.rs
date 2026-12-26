//! Journal telemetry aggregation queries (SQLite).

use std::collections::BTreeMap;
use std::path::Path;

use chrono::TimeZone;
use chrono::Utc;
use orch_application::journal::ports::JournalTelemetryFilter;
use orch_application::shared::ports::PortError;
use orch_domain::{
    DailyUsagePoint, JournalTelemetryBucket, JournalTelemetrySummary, ProviderUsageSlice,
    UsageWindow,
};
use rusqlite::{Connection, Row, params};

use super::sqlite_journal_entry_repository::open_connection;

pub(super) fn summarize_blocking(
    path: &Path,
    filter: &JournalTelemetryFilter,
) -> Result<JournalTelemetrySummary, PortError> {
    let conn = open_connection(path)?;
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

pub(super) fn list_daily_usage_blocking(
    path: &Path,
    window: UsageWindow,
    now_unix_ms: i64,
    project_id: Option<&str>,
) -> Result<Vec<DailyUsagePoint>, PortError> {
    let conn = open_connection(path)?;
    let day_ms = 86_400_000_i64;
    let after = now_unix_ms.saturating_sub(i64::from(window.day_count()) * day_ms);
    let sql = "
        SELECT
            date(created_at_unix_ms / 1000, 'unixepoch') AS day,
            COALESCE(cli_provider, 'unknown') AS provider_id,
            COALESCE(
                SUM(COALESCE(cost_usd_micros, CAST(ROUND(cost_usd * 1000000) AS INTEGER), 0)),
                0
            ) AS cost_micros,
            COALESCE(SUM(COALESCE(input_tokens, 0)), 0) AS input_tokens,
            COALESCE(SUM(COALESCE(output_tokens, 0)), 0) AS output_tokens
        FROM journal_entries
        WHERE created_at_unix_ms >= ?1
          AND (?2 IS NULL OR project_id = ?2)
        GROUP BY day, provider_id
        ORDER BY day ASC
    ";
    let mut stmt = conn
        .prepare(sql)
        .map_err(|e| PortError::Repository(format!("prepare daily usage: {e}")))?;
    let mut rows = stmt
        .query(params![after, project_id])
        .map_err(|e| PortError::Repository(format!("query daily usage: {e}")))?;

    let mut per_day: BTreeMap<String, (u64, u64, u64, Vec<ProviderUsageSlice>)> = BTreeMap::new();
    while let Some(row) = rows.next().map_err(|e| PortError::Repository(format!("fetch: {e}")))? {
        let day: String = row.get(0).map_err(|e| row_err("day", e))?;
        let provider_id: String = row.get(1).map_err(|e| row_err("provider_id", e))?;
        let cost_micros: i64 = row.get(2).map_err(|e| row_err("cost_micros", e))?;
        let input_tokens: i64 = row.get(3).map_err(|e| row_err("input_tokens", e))?;
        let output_tokens: i64 = row.get(4).map_err(|e| row_err("output_tokens", e))?;
        let slice = ProviderUsageSlice::new(
            provider_id,
            u64::try_from(cost_micros.max(0)).map_err(|e| PortError::Repository(e.to_string()))?,
            u64::try_from(input_tokens.max(0)).map_err(|e| PortError::Repository(e.to_string()))?,
            u64::try_from(output_tokens.max(0))
                .map_err(|e| PortError::Repository(e.to_string()))?,
        );
        let entry = per_day.entry(day).or_insert((0, 0, 0, Vec::new()));
        entry.0 = entry.0.saturating_add(slice.cost_usd_micros());
        entry.1 = entry.1.saturating_add(slice.input_tokens());
        entry.2 = entry.2.saturating_add(slice.output_tokens());
        entry.3.push(slice);
    }

    let per_day: BTreeMap<String, DailyUsagePoint> = per_day
        .into_iter()
        .map(|(day, (cost, input, output, breakdown))| {
            (day.clone(), DailyUsagePoint::new(day, cost, input, output, breakdown))
        })
        .collect();

    Ok(fill_missing_days(per_day, window, now_unix_ms))
}

fn fill_missing_days(
    mut per_day: BTreeMap<String, DailyUsagePoint>,
    window: UsageWindow,
    now_unix_ms: i64,
) -> Vec<DailyUsagePoint> {
    let mut series = Vec::with_capacity(window.day_count() as usize);
    let day_ms = 86_400_000_i64;
    for offset in (0..i64::from(window.day_count())).rev() {
        let ts = now_unix_ms.saturating_sub(offset * day_ms);
        let day = unix_ms_to_day(ts);
        let point = per_day
            .remove(&day)
            .unwrap_or_else(|| DailyUsagePoint::new(day.clone(), 0, 0, 0, Vec::new()));
        series.push(point);
    }
    series
}

fn unix_ms_to_day(ms: i64) -> String {
    let secs = ms / 1000;
    Utc.timestamp_opt(secs, 0)
        .single()
        .map_or_else(|| "1970-01-01".to_owned(), |dt| dt.format("%Y-%m-%d").to_string())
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

#[cfg(test)]
mod tests {
    use super::unix_ms_to_day;

    #[test]
    fn epoch_day_format() {
        assert_eq!(unix_ms_to_day(0), "1970-01-01");
    }
}

//! [`JournalEntryRepository`] SQLite adapter for `~/.orch-v3/journal.db`.

use std::path::{Path, PathBuf};

use async_trait::async_trait;
use orch_application::journal::ports::{
    JournalEntryRepository, JournalListCriteria, JournalListResult, JournalTelemetryFilter,
};
use orch_application::shared::ports::PortError;
use orch_domain::{
    CardId, CardStage, CliProviderId, DailyUsagePoint, JournalActorKind, JournalEntry,
    JournalEntryId, JournalEntryRecord, JournalEntryStatus, JournalSortOrder, JournalSource,
    JournalTelemetrySummary, ProjectId, TerminalScope, TerminalSessionId, UsageWindow,
};
use rusqlite::{Connection, Row, params, types::Value};

use super::journal_db_paths::journal_db_path;
use crate::shared::rename_first_stage;
use crate::shared::safe_project_path::guard_persistence_file_path;

const SCHEMA_VERSION: u32 = 3;

/// Persisted journal rows in SQLite.
pub struct SqliteJournalEntryRepository {
    db_path: PathBuf,
}

impl SqliteJournalEntryRepository {
    /// Production adapter using the default journal path.
    #[must_use]
    pub fn new() -> Self {
        Self { db_path: journal_db_path() }
    }

    /// Opens the store at an explicit path (`config_dir/journal.db` in bootstrap).
    #[must_use]
    pub fn with_db_path(db_path: PathBuf) -> Self {
        Self { db_path }
    }
}

impl Default for SqliteJournalEntryRepository {
    fn default() -> Self {
        Self::new()
    }
}

fn guard_db_path(path: &Path) -> Result<(), PortError> {
    guard_persistence_file_path(path, "journal database")
}

pub(super) fn open_connection(path: &Path) -> Result<Connection, PortError> {
    guard_db_path(path)?;
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)
            .map_err(|e| PortError::Repository(format!("mkdir {}: {e}", parent.display())))?;
    }
    let conn = Connection::open(path)
        .map_err(|e| PortError::Repository(format!("open sqlite {}: {e}", path.display())))?;
    conn.execute_batch("PRAGMA foreign_keys = ON;")
        .map_err(|e| PortError::Repository(format!("pragma: {e}")))?;
    ensure_schema(&conn)?;
    Ok(conn)
}

fn ensure_schema(conn: &Connection) -> Result<(), PortError> {
    conn.execute_batch(
        "
        CREATE TABLE IF NOT EXISTS journal_meta (
            key TEXT PRIMARY KEY NOT NULL,
            value TEXT NOT NULL
        );
        CREATE TABLE IF NOT EXISTS journal_entries (
            id TEXT PRIMARY KEY NOT NULL,
            source TEXT NOT NULL,
            actor_kind TEXT NOT NULL,
            actor_name TEXT NOT NULL,
            command_or_title TEXT NOT NULL,
            working_directory TEXT NOT NULL,
            git_branch TEXT,
            cli_provider TEXT,
            scope TEXT,
            project_id TEXT,
            card_id TEXT,
            terminal_id TEXT,
            status TEXT NOT NULL,
            exit_code INTEGER,
            duration_ms INTEGER,
            cost_usd REAL,
            input_tokens INTEGER,
            output_tokens INTEGER,
            cache_read_tokens INTEGER,
            output_summary TEXT,
            created_at_unix_ms INTEGER NOT NULL
        );
        CREATE INDEX IF NOT EXISTS journal_entries_created_at ON journal_entries(created_at_unix_ms);
        CREATE INDEX IF NOT EXISTS journal_entries_project_id ON journal_entries(project_id);
        CREATE INDEX IF NOT EXISTS journal_entries_card_id ON journal_entries(card_id);
        ",
    )
    .map_err(|e| PortError::Repository(format!("schema: {e}")))?;
    migrate_schema(conn)?;
    set_meta(conn, "schema_version", &SCHEMA_VERSION.to_string())?;
    Ok(())
}

fn migrate_schema(conn: &Connection) -> Result<(), PortError> {
    let version = read_schema_version(conn);
    if version >= SCHEMA_VERSION {
        return Ok(());
    }
    if version < 2 {
        conn.execute_batch(
            "
            ALTER TABLE journal_entries ADD COLUMN agent_profile_id TEXT;
            ALTER TABLE journal_entries ADD COLUMN stage TEXT;
            ALTER TABLE journal_entries ADD COLUMN cost_usd_micros INTEGER;
            CREATE INDEX IF NOT EXISTS journal_entries_agent_profile_id ON journal_entries(agent_profile_id);
            CREATE INDEX IF NOT EXISTS journal_entries_stage ON journal_entries(stage);
            ",
        )
        .map_err(|e| PortError::Repository(format!("migrate journal v2: {e}")))?;
    }
    if version == 2 {
        rename_first_stage(conn, "journal_entries", "stage")?;
    }
    Ok(())
}

fn read_schema_version(conn: &Connection) -> u32 {
    let raw: Option<String> = conn
        .query_row("SELECT value FROM journal_meta WHERE key = 'schema_version'", [], |row| {
            row.get(0)
        })
        .ok();
    raw.and_then(|value| value.parse().ok()).unwrap_or(1)
}

fn set_meta(conn: &Connection, key: &str, value: &str) -> Result<(), PortError> {
    conn.execute(
        "INSERT INTO journal_meta(key, value) VALUES(?1, ?2)
         ON CONFLICT(key) DO UPDATE SET value = excluded.value",
        params![key, value],
    )
    .map_err(|e| PortError::Repository(format!("meta {key}: {e}")))?;
    Ok(())
}

fn record_blocking(path: &Path, record: JournalEntryRecord) -> Result<JournalEntry, PortError> {
    let conn = open_connection(path)?;
    insert_entry(&conn, &record)?;
    Ok(JournalEntry::from_record(record))
}

fn insert_entry(conn: &Connection, record: &JournalEntryRecord) -> Result<(), PortError> {
    conn.execute(
        "INSERT INTO journal_entries (
            id, source, actor_kind, actor_name, command_or_title, working_directory,
            git_branch, cli_provider, scope, project_id, card_id, terminal_id,
            agent_profile_id, stage, status, exit_code, duration_ms, cost_usd, cost_usd_micros,
            input_tokens, output_tokens, cache_read_tokens, output_summary, created_at_unix_ms
        ) VALUES (
            ?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12,
            ?13, ?14, ?15, ?16, ?17, ?18, ?19, ?20, ?21, ?22, ?23, ?24
        )",
        params![
            record.id.as_str(),
            record.source.as_str(),
            record.actor_kind.as_str(),
            record.actor_name,
            record.command_or_title,
            record.working_directory,
            record.git_branch,
            record.cli_provider.as_ref().map(orch_domain::CliProviderId::as_str),
            record.scope.map(orch_domain::TerminalScope::as_str),
            record.project_id.as_ref().map(orch_domain::ProjectId::as_str),
            record.card_id.as_ref().map(orch_domain::CardId::as_str),
            record.terminal_id.as_ref().map(orch_domain::TerminalSessionId::as_str),
            record.agent_profile_id,
            record.stage.map(CardStage::as_str),
            record.status.as_str(),
            record.exit_code,
            record.duration_ms,
            record.cost_usd,
            record.cost_usd_micros.and_then(|micros| i64::try_from(micros).ok()),
            record.input_tokens,
            record.output_tokens,
            record.cache_read_tokens,
            record.output_summary,
            record.created_at_unix_ms,
        ],
    )
    .map_err(|e| PortError::Repository(format!("insert journal entry: {e}")))?;
    Ok(())
}

fn get_blocking(path: &Path, id: &JournalEntryId) -> Result<Option<JournalEntry>, PortError> {
    let conn = open_connection(path)?;
    let sql = format!("{ENTRY_SELECT_SQL} WHERE id = ?1");
    let mut stmt =
        conn.prepare(&sql).map_err(|e| PortError::Repository(format!("prepare get: {e}")))?;
    let mut rows = stmt
        .query(params![id.as_str()])
        .map_err(|e| PortError::Repository(format!("query get: {e}")))?;
    let Some(row) = rows.next().map_err(|e| PortError::Repository(format!("fetch get: {e}")))?
    else {
        return Ok(None);
    };
    Ok(Some(row_to_entry(row)?))
}

fn list_blocking(
    path: &Path,
    criteria: &JournalListCriteria,
) -> Result<JournalListResult, PortError> {
    let conn = open_connection(path)?;
    let (where_sql, bind_values) = build_where_clause(criteria);
    let order_sql = sort_order_sql(criteria.sort);

    let count_sql = format!("SELECT COUNT(*) FROM journal_entries{where_sql}");
    let total: i64 = conn
        .query_row(&count_sql, rusqlite::params_from_iter(bind_values.iter()), |row| row.get(0))
        .map_err(|e| PortError::Repository(format!("count journal: {e}")))?;
    let total = usize::try_from(total)
        .map_err(|e| PortError::Repository(format!("count journal overflow: {e}")))?;

    let limit_i64 = i64::try_from(criteria.limit)
        .map_err(|e| PortError::Repository(format!("limit overflow: {e}")))?;
    let offset_i64 = i64::try_from(criteria.offset)
        .map_err(|e| PortError::Repository(format!("offset overflow: {e}")))?;

    let mut bind_values = bind_values;
    bind_values.push(Value::from(limit_i64));
    bind_values.push(Value::from(offset_i64));

    let list_sql = format!("{ENTRY_SELECT_SQL}{where_sql} ORDER BY {order_sql} LIMIT ? OFFSET ?");
    let mut stmt =
        conn.prepare(&list_sql).map_err(|e| PortError::Repository(format!("prepare list: {e}")))?;
    let mut rows = stmt
        .query(rusqlite::params_from_iter(bind_values.iter()))
        .map_err(|e| PortError::Repository(format!("query list: {e}")))?;
    let mut entries = Vec::new();
    while let Some(row) =
        rows.next().map_err(|e| PortError::Repository(format!("fetch list: {e}")))?
    {
        entries.push(row_to_entry(row)?);
    }
    Ok(JournalListResult { entries, total })
}

const ENTRY_SELECT_SQL: &str = "SELECT
            id, source, actor_kind, actor_name, command_or_title, working_directory,
            git_branch, cli_provider, scope, project_id, card_id, terminal_id,
            agent_profile_id, stage, status, exit_code, duration_ms, cost_usd, cost_usd_micros,
            input_tokens, output_tokens, cache_read_tokens, output_summary, created_at_unix_ms
        FROM journal_entries ";

fn sort_order_sql(sort: JournalSortOrder) -> &'static str {
    match sort {
        JournalSortOrder::Recent => "created_at_unix_ms DESC",
        JournalSortOrder::Oldest => "created_at_unix_ms ASC",
        JournalSortOrder::Duration => "duration_ms IS NULL, duration_ms DESC",
        JournalSortOrder::Cost => "cost_usd IS NULL, cost_usd DESC",
    }
}

fn build_where_clause(criteria: &JournalListCriteria) -> (String, Vec<Value>) {
    let mut conditions: Vec<String> = Vec::new();
    let mut values: Vec<Value> = Vec::new();

    if let Some(ref search) = criteria.search {
        let trimmed = search.trim();
        if !trimmed.is_empty() {
            let pattern = format!("%{}%", escape_like(trimmed));
            conditions.push(
                "(command_or_title LIKE ? ESCAPE '\\' OR working_directory LIKE ? ESCAPE '\\')"
                    .to_owned(),
            );
            values.push(Value::from(pattern.clone()));
            values.push(Value::from(pattern));
        }
    }

    push_in_filter(&mut conditions, &mut values, "project_id", &criteria.project_ids);
    push_in_filter(&mut conditions, &mut values, "card_id", &criteria.card_ids);

    if let Some(actor) = criteria.actor_kind {
        conditions.push("actor_kind = ?".to_owned());
        values.push(Value::Text(actor.as_str().to_owned()));
    }

    if !criteria.sources.is_empty() {
        let placeholders: Vec<&str> = vec!["?"; criteria.sources.len()];
        conditions.push(format!("source IN ({})", placeholders.join(", ")));
        for source in &criteria.sources {
            values.push(Value::Text(source.as_str().to_owned()));
        }
    }

    if let Some(ref cli) = criteria.cli_provider {
        let trimmed = cli.trim();
        if !trimmed.is_empty() {
            conditions.push("cli_provider = ?".to_owned());
            values.push(Value::Text(trimmed.to_owned()));
        }
    }

    if let Some(ref profile) = criteria.agent_profile_id {
        let trimmed = profile.trim();
        if !trimmed.is_empty() {
            conditions.push("agent_profile_id = ?".to_owned());
            values.push(Value::Text(trimmed.to_owned()));
        }
    }

    if let Some(ref stage) = criteria.stage {
        let trimmed = stage.trim();
        if !trimmed.is_empty() {
            conditions.push("stage = ?".to_owned());
            values.push(Value::Text(trimmed.to_owned()));
        }
    }

    if let Some(after) = criteria.created_after_unix_ms {
        conditions.push("created_at_unix_ms >= ?".to_owned());
        values.push(Value::from(after));
    }

    if conditions.is_empty() {
        return (String::new(), values);
    }
    (format!(" WHERE {}", conditions.join(" AND ")), values)
}

fn push_in_filter(
    conditions: &mut Vec<String>,
    values: &mut Vec<Value>,
    column: &str,
    ids: &[String],
) {
    if ids.is_empty() {
        return;
    }
    let placeholders: Vec<&str> = vec!["?"; ids.len()];
    conditions.push(format!("{column} IN ({})", placeholders.join(", ")));
    for id in ids {
        values.push(Value::Text(id.clone()));
    }
}

fn escape_like(raw: &str) -> String {
    let mut out = String::with_capacity(raw.len());
    for ch in raw.chars() {
        if ch == '%' || ch == '_' || ch == '\\' {
            out.push('\\');
        }
        out.push(ch);
    }
    out
}

fn row_to_entry(row: &Row<'_>) -> Result<JournalEntry, PortError> {
    let id_raw: String = row.get(0).map_err(|e| repo_row_err("id", e))?;
    let id = JournalEntryId::new(id_raw).map_err(|e| PortError::Repository(e.to_string()))?;

    let source_raw: String = row.get(1).map_err(|e| repo_row_err("source", e))?;
    let source = JournalSource::parse(&source_raw)
        .ok_or_else(|| PortError::Repository(format!("invalid source: {source_raw}")))?;

    let actor_raw: String = row.get(2).map_err(|e| repo_row_err("actor_kind", e))?;
    let actor_kind = JournalActorKind::parse(&actor_raw)
        .ok_or_else(|| PortError::Repository(format!("invalid actor_kind: {actor_raw}")))?;

    let actor_name: String = row.get(3).map_err(|e| repo_row_err("actor_name", e))?;
    let command_or_title: String = row.get(4).map_err(|e| repo_row_err("command_or_title", e))?;
    let working_directory: String = row.get(5).map_err(|e| repo_row_err("working_directory", e))?;
    let git_branch: Option<String> = row.get(6).map_err(|e| repo_row_err("git_branch", e))?;

    let cli_provider =
        optional_cli_provider(row.get(7).map_err(|e| repo_row_err("cli_provider", e))?)?;

    let scope = optional_scope(row.get(8).map_err(|e| repo_row_err("scope", e))?)?;

    let project_id = optional_project_id(row.get(9).map_err(|e| repo_row_err("project_id", e))?)?;
    let card_id = optional_card_id(row.get(10).map_err(|e| repo_row_err("card_id", e))?)?;
    let terminal_id =
        optional_terminal_id(row.get(11).map_err(|e| repo_row_err("terminal_id", e))?)?;

    let agent_profile_id: Option<String> =
        row.get(12).map_err(|e| repo_row_err("agent_profile_id", e))?;
    let stage = optional_stage(row.get(13).map_err(|e| repo_row_err("stage", e))?)?;

    let status_raw: String = row.get(14).map_err(|e| repo_row_err("status", e))?;
    let status = JournalEntryStatus::parse(&status_raw)
        .ok_or_else(|| PortError::Repository(format!("invalid status: {status_raw}")))?;

    let exit_code: Option<i32> = row.get(15).map_err(|e| repo_row_err("exit_code", e))?;
    let duration_ms: Option<i64> = row.get(16).map_err(|e| repo_row_err("duration_ms", e))?;
    let cost_usd: Option<f64> = row.get(17).map_err(|e| repo_row_err("cost_usd", e))?;
    let cost_usd_micros =
        optional_cost_micros(row.get(18).map_err(|e| repo_row_err("cost_usd_micros", e))?)?;
    let input_tokens: Option<i64> = row.get(19).map_err(|e| repo_row_err("input_tokens", e))?;
    let output_tokens: Option<i64> = row.get(20).map_err(|e| repo_row_err("output_tokens", e))?;
    let cache_read_tokens: Option<i64> =
        row.get(21).map_err(|e| repo_row_err("cache_read_tokens", e))?;
    let output_summary: Option<String> =
        row.get(22).map_err(|e| repo_row_err("output_summary", e))?;
    let created_at_unix_ms: i64 = row.get(23).map_err(|e| repo_row_err("created_at_unix_ms", e))?;

    Ok(JournalEntry::from_record(JournalEntryRecord {
        id,
        source,
        actor_kind,
        actor_name,
        command_or_title,
        working_directory,
        git_branch,
        cli_provider,
        scope,
        project_id,
        card_id,
        terminal_id,
        agent_profile_id,
        stage,
        status,
        exit_code,
        duration_ms,
        cost_usd,
        cost_usd_micros,
        input_tokens,
        output_tokens,
        cache_read_tokens,
        output_summary,
        created_at_unix_ms,
    }))
}

fn optional_stage(raw: Option<String>) -> Result<Option<CardStage>, PortError> {
    raw.map(|value| {
        CardStage::from_work_token(&value)
            .ok_or_else(|| PortError::Repository(format!("invalid stage: {value}")))
    })
    .transpose()
}

fn optional_cost_micros(raw: Option<i64>) -> Result<Option<u64>, PortError> {
    match raw {
        None => Ok(None),
        Some(value) if value < 0 => Err(PortError::Repository("negative cost_usd_micros".into())),
        Some(value) => {
            u64::try_from(value).map(Some).map_err(|e| PortError::Repository(e.to_string()))
        }
    }
}

fn optional_cli_provider(raw: Option<String>) -> Result<Option<CliProviderId>, PortError> {
    raw.map(|value| CliProviderId::new(value).map_err(|e| PortError::Repository(e.to_string())))
        .transpose()
}

fn optional_scope(raw: Option<String>) -> Result<Option<TerminalScope>, PortError> {
    raw.map(|value| {
        TerminalScope::parse(&value)
            .ok_or_else(|| PortError::Repository(format!("invalid scope: {value}")))
    })
    .transpose()
}

fn optional_project_id(raw: Option<String>) -> Result<Option<ProjectId>, PortError> {
    raw.map(|value| ProjectId::new(value).map_err(|e| PortError::Repository(e.to_string())))
        .transpose()
}

fn optional_card_id(raw: Option<String>) -> Result<Option<CardId>, PortError> {
    raw.map(|value| CardId::new(value).map_err(|e| PortError::Repository(e.to_string())))
        .transpose()
}

fn optional_terminal_id(raw: Option<String>) -> Result<Option<TerminalSessionId>, PortError> {
    raw.map(|value| TerminalSessionId::new(value).map_err(|e| PortError::Repository(e.to_string())))
        .transpose()
}

fn repo_row_err(column: &str, err: rusqlite::Error) -> PortError {
    PortError::Repository(format!("row {column}: {err}"))
}

#[async_trait]
impl JournalEntryRepository for SqliteJournalEntryRepository {
    async fn record(&self, record: JournalEntryRecord) -> Result<JournalEntry, PortError> {
        let path = self.db_path.clone();
        tokio::task::spawn_blocking(move || record_blocking(&path, record))
            .await
            .map_err(|e| PortError::Repository(format!("record join: {e}")))?
    }

    async fn get(&self, id: &JournalEntryId) -> Result<Option<JournalEntry>, PortError> {
        let path = self.db_path.clone();
        let id = id.clone();
        tokio::task::spawn_blocking(move || get_blocking(&path, &id))
            .await
            .map_err(|e| PortError::Repository(format!("get join: {e}")))?
    }

    async fn list(&self, criteria: &JournalListCriteria) -> Result<JournalListResult, PortError> {
        let path = self.db_path.clone();
        let criteria = criteria.clone();
        tokio::task::spawn_blocking(move || list_blocking(&path, &criteria))
            .await
            .map_err(|e| PortError::Repository(format!("list join: {e}")))?
    }

    async fn summarize_telemetry(
        &self,
        filter: &JournalTelemetryFilter,
    ) -> Result<JournalTelemetrySummary, PortError> {
        let path = self.db_path.clone();
        let filter = filter.clone();
        tokio::task::spawn_blocking(move || {
            super::sqlite_journal_telemetry::summarize_blocking(&path, &filter)
        })
        .await
        .map_err(|e| PortError::Repository(format!("summarize join: {e}")))?
    }

    async fn list_daily_usage_series(
        &self,
        window: UsageWindow,
        now_unix_ms: i64,
        project_id: Option<&str>,
    ) -> Result<Vec<DailyUsagePoint>, PortError> {
        let path = self.db_path.clone();
        let project_owned = project_id.map(str::to_owned);
        tokio::task::spawn_blocking(move || {
            super::sqlite_journal_telemetry::list_daily_usage_blocking(
                &path,
                window,
                now_unix_ms,
                project_owned.as_deref(),
            )
        })
        .await
        .map_err(|e| PortError::Repository(format!("daily usage join: {e}")))?
    }
}

#[cfg(test)]
mod tests {
    use super::{get_blocking, record_blocking};
    use orch_domain::{
        JournalActorKind, JournalEntryId, JournalEntryRecord, JournalEntryStatus, JournalSource,
    };
    use tempfile::TempDir;

    fn sample_record(id: &str) -> JournalEntryRecord {
        JournalEntryRecord {
            id: JournalEntryId::new(id.to_string()).expect("id"),
            source: JournalSource::Terminal,
            actor_kind: JournalActorKind::User,
            actor_name: "shell".to_string(),
            command_or_title: "echo hello".to_string(),
            working_directory: "/tmp".to_string(),
            git_branch: None,
            cli_provider: None,
            scope: None,
            project_id: None,
            card_id: None,
            terminal_id: None,
            agent_profile_id: None,
            stage: None,
            status: JournalEntryStatus::Success,
            exit_code: Some(0),
            duration_ms: Some(12),
            cost_usd: None,
            cost_usd_micros: None,
            input_tokens: None,
            output_tokens: None,
            cache_read_tokens: None,
            output_summary: Some("hello".to_string()),
            created_at_unix_ms: 1_700_000_000_000,
        }
    }

    #[test]
    fn get_by_id_returns_row_and_missing_is_none() {
        let dir = TempDir::new().expect("dir");
        let path = dir.path().join("journal.db");
        let record = sample_record("entry-a");
        record_blocking(&path, record).expect("record");

        let found = get_blocking(&path, &JournalEntryId::new("entry-a".to_string()).expect("id"))
            .expect("get")
            .expect("some");
        assert_eq!(found.id().as_str(), "entry-a");
        assert_eq!(found.command_or_title(), "echo hello");

        let missing = get_blocking(&path, &JournalEntryId::new("missing".to_string()).expect("id"))
            .expect("get missing");
        assert!(missing.is_none());
    }

    #[test]
    fn entries_of_the_first_stage_are_read_under_its_current_name() {
        let dir = tempfile::tempdir().expect("temp");
        let path = dir.path().join("journal.db");
        let conn = super::open_connection(&path).expect("open");
        conn.execute_batch(
            "UPDATE journal_meta SET value = '2' WHERE key = 'schema_version';
             INSERT INTO journal_entries (id, source, actor_kind, actor_name, command_or_title,
                 working_directory, status, created_at_unix_ms, stage)
             VALUES ('e', 'activity', 'agent', 'a', 't', '', 'success', 1, 'refinement');",
        )
        .expect("row of version 2");
        drop(conn);
        let conn = super::open_connection(&path).expect("reopen");
        let stage: String = conn
            .query_row("SELECT stage FROM journal_entries", [], |row| row.get(0))
            .expect("stage");
        assert_eq!(stage, "specify");
    }
}

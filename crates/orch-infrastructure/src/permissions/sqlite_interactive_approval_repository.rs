//! SQLite [`InteractiveApprovalRepository`] (`config_dir/approvals.db`).

use std::path::{Path, PathBuf};

use async_trait::async_trait;
use orch_application::permissions::ports::InteractiveApprovalRepository;
use orch_application::shared::ports::PortError;
use orch_domain::{
    AgentProfileSlug, CardStage, InteractiveApprovalId, InteractiveApprovalRecord,
    InteractiveApprovalRequest, InteractiveApprovalStatus, PermissionMode, ProjectId,
    RequestedActionKind,
};
use rusqlite::{Connection, Row, params};

use crate::shared::safe_project_path::guard_persistence_file_path;

const SCHEMA_VERSION: u32 = 1;

/// SQLite-backed interactive approval store.
pub struct SqliteInteractiveApprovalRepository {
    db_path: PathBuf,
}

impl SqliteInteractiveApprovalRepository {
    /// Opens at `config_dir/approvals.db`.
    #[must_use]
    pub fn with_db_path(db_path: PathBuf) -> Self {
        Self { db_path }
    }
}

fn guard_db(path: &Path) -> Result<(), PortError> {
    guard_persistence_file_path(path, "approvals database")
}

fn open(path: &Path) -> Result<Connection, PortError> {
    guard_db(path)?;
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)
            .map_err(|e| PortError::Repository(format!("mkdir {}: {e}", parent.display())))?;
    }
    let conn = Connection::open(path)
        .map_err(|e| PortError::Repository(format!("open sqlite {}: {e}", path.display())))?;
    ensure_schema(&conn)?;
    Ok(conn)
}

fn ensure_schema(conn: &Connection) -> Result<(), PortError> {
    conn.execute_batch(
        "
        CREATE TABLE IF NOT EXISTS interactive_approval_meta (
            key TEXT PRIMARY KEY NOT NULL,
            value TEXT NOT NULL
        );
        CREATE TABLE IF NOT EXISTS interactive_approvals (
            id TEXT PRIMARY KEY NOT NULL,
            project_id TEXT,
            agent_profile_slug TEXT NOT NULL,
            stage TEXT NOT NULL,
            action_kind TEXT NOT NULL,
            target TEXT NOT NULL,
            command_or_detail TEXT,
            risk_rationale TEXT NOT NULL,
            permission_ceiling_mode TEXT NOT NULL,
            status TEXT NOT NULL,
            session_grant_active INTEGER NOT NULL,
            decided_by TEXT,
            decision_rationale TEXT,
            created_at_unix_ms INTEGER NOT NULL,
            updated_at_unix_ms INTEGER NOT NULL
        );
        CREATE INDEX IF NOT EXISTS idx_interactive_approvals_status
            ON interactive_approvals(status);
        CREATE INDEX IF NOT EXISTS idx_interactive_approvals_project
            ON interactive_approvals(project_id);
        ",
    )
    .map_err(|e| PortError::Repository(format!("schema: {e}")))?;
    let version: i64 = conn
        .query_row(
            "SELECT value FROM interactive_approval_meta WHERE key = 'schema_version'",
            [],
            |row| row.get(0),
        )
        .unwrap_or(0);
    if version == 0 {
        conn.execute(
            "INSERT OR IGNORE INTO interactive_approval_meta (key, value) VALUES ('schema_version', ?1)",
            params![SCHEMA_VERSION.to_string()],
        )
        .map_err(|e| PortError::Repository(format!("meta: {e}")))?;
    }
    Ok(())
}

fn row_get<T: rusqlite::types::FromSql>(row: &Row<'_>, idx: usize) -> Result<T, PortError> {
    row.get(idx).map_err(|e| PortError::Repository(format!("row col {idx}: {e}")))
}

fn row_to_request(row: &Row<'_>) -> Result<InteractiveApprovalRequest, PortError> {
    let id = InteractiveApprovalId::new(row_get::<String>(row, 0)?)
        .map_err(|e| PortError::Repository(e.to_string()))?;
    let project_raw: Option<String> = row_get(row, 1)?;
    let project_id = match project_raw {
        None => None,
        Some(value) if value.is_empty() => None,
        Some(value) => {
            Some(ProjectId::new(value).map_err(|e| PortError::Repository(e.to_string()))?)
        }
    };
    let agent_profile_slug = AgentProfileSlug::new(row_get::<String>(row, 2)?)
        .map_err(|e| PortError::Repository(e.to_string()))?;
    let stage_raw = row_get::<String>(row, 3)?;
    let stage = CardStage::from_work_token(&stage_raw)
        .ok_or_else(|| PortError::Repository(format!("invalid stage: {stage_raw}")))?;
    let action_kind = RequestedActionKind::from_str_token(&row_get::<String>(row, 4)?)
        .map_err(|e| PortError::Repository(e.to_string()))?;
    let permission_ceiling_mode = PermissionMode::from_str_token(&row_get::<String>(row, 8)?)
        .map_err(|e| PortError::Repository(e.to_string()))?;
    let status = InteractiveApprovalStatus::from_str_token(&row_get::<String>(row, 9)?)
        .map_err(|e| PortError::Repository(e.to_string()))?;
    let session_grant_active = row_get::<i64>(row, 10)? != 0;
    let record = InteractiveApprovalRecord {
        id,
        project_id,
        agent_profile_slug,
        stage,
        action_kind,
        target: row_get(row, 5)?,
        command_or_detail: row_get(row, 6)?,
        risk_rationale: row_get(row, 7)?,
        permission_ceiling_mode,
        status,
        session_grant_active,
        decided_by: row_get(row, 11)?,
        decision_rationale: row_get(row, 12)?,
        created_at_unix_ms: row_get(row, 13)?,
        updated_at_unix_ms: row_get(row, 14)?,
    };
    Ok(InteractiveApprovalRequest::restore(record))
}

const SELECT_COLS: &str = "id, project_id, agent_profile_slug, stage, action_kind, target,
    command_or_detail, risk_rationale, permission_ceiling_mode, status, session_grant_active,
    decided_by, decision_rationale, created_at_unix_ms, updated_at_unix_ms";

#[async_trait]
impl InteractiveApprovalRepository for SqliteInteractiveApprovalRepository {
    async fn list(
        &self,
        project_id: Option<&ProjectId>,
        status: Option<InteractiveApprovalStatus>,
    ) -> Result<Vec<InteractiveApprovalRequest>, PortError> {
        let path = self.db_path.clone();
        let project_token = project_id.map(|id| id.as_str().to_owned());
        let status_token = status.map(InteractiveApprovalStatus::as_str).map(str::to_owned);
        tokio::task::spawn_blocking(move || list_blocking(&path, project_token, status_token))
            .await
            .map_err(|e| PortError::Repository(format!("join list approvals: {e}")))?
    }

    async fn find_by_id(
        &self,
        id: &InteractiveApprovalId,
    ) -> Result<Option<InteractiveApprovalRequest>, PortError> {
        let path = self.db_path.clone();
        let id_token = id.as_str().to_owned();
        tokio::task::spawn_blocking(move || find_blocking(&path, &id_token))
            .await
            .map_err(|e| PortError::Repository(format!("join find approval: {e}")))?
    }

    async fn save(&self, item: &InteractiveApprovalRequest) -> Result<(), PortError> {
        let path = self.db_path.clone();
        let snapshot = item.clone();
        tokio::task::spawn_blocking(move || save_blocking(&path, &snapshot))
            .await
            .map_err(|e| PortError::Repository(format!("join save approval: {e}")))?
    }

    async fn count_pending(&self, project_id: Option<&ProjectId>) -> Result<u32, PortError> {
        let path = self.db_path.clone();
        let project_token = project_id.map(|id| id.as_str().to_owned());
        tokio::task::spawn_blocking(move || count_pending_blocking(&path, project_token))
            .await
            .map_err(|e| PortError::Repository(format!("join count approvals: {e}")))?
    }
}

fn list_blocking(
    path: &Path,
    project_id: Option<String>,
    status: Option<String>,
) -> Result<Vec<InteractiveApprovalRequest>, PortError> {
    let conn = open(path)?;
    let mut sql = format!("SELECT {SELECT_COLS} FROM interactive_approvals WHERE 1=1");
    let mut bindings: Vec<String> = Vec::new();
    if let Some(pid) = project_id {
        sql.push_str(" AND project_id = ?");
        bindings.push(pid);
    }
    if let Some(st) = status {
        sql.push_str(" AND status = ?");
        bindings.push(st);
    }
    sql.push_str(" ORDER BY created_at_unix_ms DESC");

    let mut stmt =
        conn.prepare(&sql).map_err(|e| PortError::Repository(format!("prepare list: {e}")))?;
    let rows = match bindings.len() {
        0 => stmt.query([]),
        1 => stmt.query(params![bindings[0]]),
        2 => stmt.query(params![bindings[0], bindings[1]]),
        _ => unreachable!("at most two filters"),
    }
    .map_err(|e| PortError::Repository(format!("query list: {e}")))?;

    let mut items = Vec::new();
    let mut rows = rows;
    while let Some(row) = rows.next().map_err(|e| PortError::Repository(format!("fetch: {e}")))? {
        items.push(row_to_request(row)?);
    }
    Ok(items)
}

fn find_blocking(path: &Path, id: &str) -> Result<Option<InteractiveApprovalRequest>, PortError> {
    let conn = open(path)?;
    let mut stmt = conn
        .prepare(&format!("SELECT {SELECT_COLS} FROM interactive_approvals WHERE id = ?1"))
        .map_err(|e| PortError::Repository(format!("prepare find: {e}")))?;
    let mut rows =
        stmt.query(params![id]).map_err(|e| PortError::Repository(format!("query find: {e}")))?;
    let found = rows.next().map_err(|e| PortError::Repository(format!("fetch find: {e}")))?;
    found.map(row_to_request).transpose()
}

fn save_blocking(path: &Path, item: &InteractiveApprovalRequest) -> Result<(), PortError> {
    let conn = open(path)?;
    let record = item.to_record();
    let project_id = record.project_id.as_ref().map(|id| id.as_str().to_owned());
    conn.execute(
        "INSERT INTO interactive_approvals (
            id, project_id, agent_profile_slug, stage, action_kind, target, command_or_detail,
            risk_rationale, permission_ceiling_mode, status, session_grant_active, decided_by,
            decision_rationale, created_at_unix_ms, updated_at_unix_ms
         ) VALUES (?1,?2,?3,?4,?5,?6,?7,?8,?9,?10,?11,?12,?13,?14,?15)
         ON CONFLICT(id) DO UPDATE SET
            project_id=excluded.project_id,
            agent_profile_slug=excluded.agent_profile_slug,
            stage=excluded.stage,
            action_kind=excluded.action_kind,
            target=excluded.target,
            command_or_detail=excluded.command_or_detail,
            risk_rationale=excluded.risk_rationale,
            permission_ceiling_mode=excluded.permission_ceiling_mode,
            status=excluded.status,
            session_grant_active=excluded.session_grant_active,
            decided_by=excluded.decided_by,
            decision_rationale=excluded.decision_rationale,
            updated_at_unix_ms=excluded.updated_at_unix_ms",
        params![
            record.id.as_str(),
            project_id,
            record.agent_profile_slug.as_str(),
            record.stage.as_str(),
            record.action_kind.as_str(),
            record.target,
            record.command_or_detail,
            record.risk_rationale,
            record.permission_ceiling_mode.as_str(),
            record.status.as_str(),
            i64::from(record.session_grant_active),
            record.decided_by,
            record.decision_rationale,
            record.created_at_unix_ms,
            record.updated_at_unix_ms,
        ],
    )
    .map_err(|e| PortError::Repository(format!("upsert approval: {e}")))?;
    Ok(())
}

fn count_pending_blocking(path: &Path, project_id: Option<String>) -> Result<u32, PortError> {
    let conn = open(path)?;
    let count: i64 = project_id
        .map_or_else(
            || {
                conn.query_row(
                    "SELECT COUNT(*) FROM interactive_approvals WHERE status = 'pending'",
                    [],
                    |row| row.get(0),
                )
            },
            |pid| {
                conn.query_row(
                    "SELECT COUNT(*) FROM interactive_approvals WHERE status = 'pending' AND project_id = ?1",
                    params![pid],
                    |row| row.get(0),
                )
            },
        )
        .map_err(|e| PortError::Repository(format!("count pending: {e}")))?;
    u32::try_from(count).map_err(|e| PortError::Repository(format!("count overflow: {e}")))
}

#[cfg(test)]
mod tests {
    use super::*;
    use orch_domain::RequestedAction;
    use tempfile::NamedTempFile;

    #[test]
    fn round_trip_pending_approval() {
        let file = NamedTempFile::new().expect("temp");
        let path = file.path().to_path_buf();
        let slug = AgentProfileSlug::new("refiner").expect("slug");
        let id = InteractiveApprovalId::new("iap-test-1").expect("id");
        let action =
            RequestedAction::new(RequestedActionKind::FileWrite, "/tmp/demo", None, "risk");
        let request = InteractiveApprovalRequest::new_pending(
            id,
            None,
            slug,
            CardStage::Specify,
            &action,
            PermissionMode::ReadOnly,
            1,
        );
        save_blocking(&path, &request).expect("save");
        let loaded = find_blocking(&path, "iap-test-1").expect("find").expect("row");
        assert_eq!(loaded.id().as_str(), "iap-test-1");
        assert_eq!(loaded.status(), InteractiveApprovalStatus::Pending);
    }
}

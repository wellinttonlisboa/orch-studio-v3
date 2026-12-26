//! SQLite [`LabelGroupRepository`].

use std::path::{Path, PathBuf};

use orch_application::board::ports::LabelGroupRepository;
use orch_application::shared::ports::PortError;
use orch_domain::{CardLabel, CardLabelId, LabelGroup, LabelGroupId};
use rusqlite::{Connection, Row, params};

const SCHEMA_VERSION: u32 = 1;

/// SQLite store at `{config_dir}/label_groups.db`.
pub struct SqliteLabelGroupRepository {
    db_path: PathBuf,
}

impl SqliteLabelGroupRepository {
    #[must_use]
    pub fn with_db_path(db_path: PathBuf) -> Self {
        Self { db_path }
    }
}

fn open(path: &Path) -> Result<Connection, PortError> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)
            .map_err(|e| PortError::Repository(format!("mkdir {}: {e}", parent.display())))?;
    }
    let conn = Connection::open(path)
        .map_err(|e| PortError::Repository(format!("open sqlite {}: {e}", path.display())))?;
    conn.execute_batch(
        "
        CREATE TABLE IF NOT EXISTS label_group_meta (
            key TEXT PRIMARY KEY NOT NULL,
            value TEXT NOT NULL
        );
        CREATE TABLE IF NOT EXISTS label_groups (
            id TEXT PRIMARY KEY NOT NULL,
            name TEXT NOT NULL,
            project_id TEXT,
            ordinal INTEGER NOT NULL,
            labels_json TEXT NOT NULL
        );
        ",
    )
    .map_err(|e| PortError::Repository(format!("schema: {e}")))?;
    let version: i64 = conn
        .query_row("SELECT value FROM label_group_meta WHERE key = 'schema_version'", [], |row| {
            row.get(0)
        })
        .unwrap_or(0);
    if version == 0 {
        conn.execute(
            "INSERT OR IGNORE INTO label_group_meta (key, value) VALUES ('schema_version', ?1)",
            params![SCHEMA_VERSION.to_string()],
        )
        .map_err(|e| PortError::Repository(format!("meta: {e}")))?;
    }
    Ok(conn)
}

#[derive(serde::Deserialize, serde::Serialize)]
struct LabelJson {
    id: String,
    name: String,
    swatch: String,
}

fn row_to_group(row: &Row<'_>) -> rusqlite::Result<LabelGroup> {
    let id_raw: String = row.get(0)?;
    let name: String = row.get(1)?;
    let project_id: Option<String> = row.get(2)?;
    let ordinal: i64 = row.get(3)?;
    let labels_json: String = row.get(4)?;
    let id = LabelGroupId::new(id_raw)
        .map_err(|e| rusqlite::Error::ToSqlConversionFailure(Box::new(e)))?;
    let mut group = LabelGroup::new(id.clone(), name, project_id, ordinal as u32)
        .map_err(|e| rusqlite::Error::ToSqlConversionFailure(Box::new(e)))?;
    let label_rows: Vec<LabelJson> = serde_json::from_str(&labels_json)
        .map_err(|e| rusqlite::Error::ToSqlConversionFailure(Box::new(e)))?;
    let mut labels = Vec::with_capacity(label_rows.len());
    for label_row in label_rows {
        let label_id = CardLabelId::new(label_row.id)
            .map_err(|e| rusqlite::Error::ToSqlConversionFailure(Box::new(e)))?;
        labels.push(
            CardLabel::new(label_id, id.clone(), label_row.name, label_row.swatch)
                .map_err(|e| rusqlite::Error::ToSqlConversionFailure(Box::new(e)))?,
        );
    }
    group.set_labels(labels);
    Ok(group)
}

fn list_blocking(path: &Path, project_id: Option<String>) -> Result<Vec<LabelGroup>, PortError> {
    let conn = open(path)?;
    let mut out = Vec::new();
    if let Some(pid) = project_id {
        let mut stmt = conn
            .prepare(
                "SELECT id, name, project_id, ordinal, labels_json FROM label_groups \
                 WHERE project_id IS NULL OR project_id = ?1 ORDER BY ordinal, name",
            )
            .map_err(|e| PortError::Repository(e.to_string()))?;
        let rows = stmt
            .query_map(params![pid], row_to_group)
            .map_err(|e| PortError::Repository(e.to_string()))?;
        for row in rows {
            out.push(row.map_err(|e| PortError::Repository(e.to_string()))?);
        }
    } else {
        let mut stmt = conn
            .prepare(
                "SELECT id, name, project_id, ordinal, labels_json FROM label_groups \
                 WHERE project_id IS NULL ORDER BY ordinal, name",
            )
            .map_err(|e| PortError::Repository(e.to_string()))?;
        let rows =
            stmt.query_map([], row_to_group).map_err(|e| PortError::Repository(e.to_string()))?;
        for row in rows {
            out.push(row.map_err(|e| PortError::Repository(e.to_string()))?);
        }
    }
    Ok(out)
}

fn upsert_blocking(path: &Path, group: &LabelGroup) -> Result<(), PortError> {
    let conn = open(path)?;
    let labels_json: Vec<LabelJson> = group
        .labels()
        .iter()
        .map(|label| LabelJson {
            id: label.id().as_str().to_owned(),
            name: label.name().to_owned(),
            swatch: label.swatch().to_owned(),
        })
        .collect();
    let encoded =
        serde_json::to_string(&labels_json).map_err(|e| PortError::Repository(e.to_string()))?;
    conn.execute(
        "INSERT INTO label_groups (id, name, project_id, ordinal, labels_json) \
         VALUES (?1, ?2, ?3, ?4, ?5) \
         ON CONFLICT(id) DO UPDATE SET \
         name = excluded.name, project_id = excluded.project_id, \
         ordinal = excluded.ordinal, labels_json = excluded.labels_json",
        params![
            group.id().as_str(),
            group.name(),
            group.project_id(),
            i64::from(group.ordinal()),
            encoded,
        ],
    )
    .map_err(|e| PortError::Repository(e.to_string()))?;
    Ok(())
}

fn delete_blocking(path: &Path, id: &str, project_id: Option<&str>) -> Result<(), PortError> {
    let conn = open(path)?;
    let changed = project_id
        .map_or_else(
            || conn.execute("DELETE FROM label_groups WHERE id = ?1 AND project_id IS NULL", params![id]),
            |pid| {
                conn.execute(
                    "DELETE FROM label_groups WHERE id = ?1 AND (project_id IS NULL OR project_id = ?2)",
                    params![id, pid],
                )
            },
        )
        .map_err(|e| PortError::Repository(e.to_string()))?;
    if changed == 0 {
        return Err(PortError::Validation("label group not found".to_owned()));
    }
    Ok(())
}

#[async_trait::async_trait]
impl LabelGroupRepository for SqliteLabelGroupRepository {
    async fn list_for_scope(
        &self,
        project_id: Option<&orch_domain::ProjectId>,
    ) -> Result<Vec<LabelGroup>, PortError> {
        let path = self.db_path.clone();
        let project_token = project_id.map(|id| id.as_str().to_owned());
        tokio::task::spawn_blocking(move || list_blocking(&path, project_token))
            .await
            .map_err(|e| PortError::Repository(format!("join list labels: {e}")))?
    }

    async fn upsert(&self, group: &LabelGroup) -> Result<(), PortError> {
        let path = self.db_path.clone();
        let snapshot = group.clone();
        tokio::task::spawn_blocking(move || upsert_blocking(&path, &snapshot))
            .await
            .map_err(|e| PortError::Repository(format!("join upsert labels: {e}")))?
    }

    async fn delete(
        &self,
        id: &LabelGroupId,
        project_id: Option<&orch_domain::ProjectId>,
    ) -> Result<(), PortError> {
        let path = self.db_path.clone();
        let id_token = id.as_str().to_owned();
        let project_token = project_id.map(|pid| pid.as_str().to_owned());
        tokio::task::spawn_blocking(move || {
            delete_blocking(&path, &id_token, project_token.as_deref())
        })
        .await
        .map_err(|e| PortError::Repository(format!("join delete labels: {e}")))?
    }
}

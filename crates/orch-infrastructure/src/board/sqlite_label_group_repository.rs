//! SQLite [`LabelGroupRepository`].

use orch_application::board::ports::LabelGroupRepository;
use orch_application::shared::ports::PortError;
use orch_domain::{CardLabel, CardLabelId, LabelGroup, LabelGroupId};
use rusqlite::{Row, params};

use crate::shared::database::Database;

/// Label groups of this machine.
pub struct SqliteLabelGroupRepository {
    database: Database,
}

impl SqliteLabelGroupRepository {
    #[must_use]
    pub const fn new(database: Database) -> Self {
        Self { database }
    }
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

fn list_blocking(
    database: &Database,
    project_id: Option<String>,
) -> Result<Vec<LabelGroup>, PortError> {
    let conn = database.open()?;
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

fn upsert_blocking(database: &Database, group: &LabelGroup) -> Result<(), PortError> {
    let conn = database.open()?;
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

fn delete_blocking(
    database: &Database,
    id: &str,
    project_id: Option<&str>,
) -> Result<(), PortError> {
    let conn = database.open()?;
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
        let database = self.database.clone();
        let project_token = project_id.map(|id| id.as_str().to_owned());
        tokio::task::spawn_blocking(move || list_blocking(&database, project_token))
            .await
            .map_err(|e| PortError::Repository(format!("join list labels: {e}")))?
    }

    async fn upsert(&self, group: &LabelGroup) -> Result<(), PortError> {
        let database = self.database.clone();
        let snapshot = group.clone();
        tokio::task::spawn_blocking(move || upsert_blocking(&database, &snapshot))
            .await
            .map_err(|e| PortError::Repository(format!("join upsert labels: {e}")))?
    }

    async fn delete(
        &self,
        id: &LabelGroupId,
        project_id: Option<&orch_domain::ProjectId>,
    ) -> Result<(), PortError> {
        let database = self.database.clone();
        let id_token = id.as_str().to_owned();
        let project_token = project_id.map(|pid| pid.as_str().to_owned());
        tokio::task::spawn_blocking(move || {
            delete_blocking(&database, &id_token, project_token.as_deref())
        })
        .await
        .map_err(|e| PortError::Repository(format!("join delete labels: {e}")))?
    }
}

//! [`SharedLabelGroupRepository`].

use application::board::ports::LabelGroupRepository;
use application::shared::ports::PortError;
use domain::{CardLabel, CardLabelId, LabelGroup, LabelGroupId, ProjectId};
use rusqlite::{Connection, params};
use serde::{Deserialize, Serialize};

use crate::project::ProjectFiles;
use crate::shared::database::Database;

pub const LABELS_FILE: &str = "labels.json";

#[derive(Debug, Default, Serialize, Deserialize)]
pub(super) struct LabelsFile {
    #[serde(default)]
    pub(super) groups: Vec<StoredGroup>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub(super) struct StoredGroup {
    pub(super) id: String,
    pub(super) name: String,
    pub(super) ordinal: u32,
    pub(super) labels: Vec<StoredLabel>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub(super) struct StoredLabel {
    pub(super) id: String,
    pub(super) name: String,
    pub(super) swatch: String,
}

impl StoredGroup {
    fn new(group: &LabelGroup) -> Self {
        let label = |own: &CardLabel| StoredLabel {
            id: own.id().as_str().to_owned(),
            name: own.name().to_owned(),
            swatch: own.swatch().to_owned(),
        };
        Self {
            id: group.id().as_str().to_owned(),
            name: group.name().to_owned(),
            ordinal: group.ordinal(),
            labels: group.labels().iter().map(label).collect(),
        }
    }

    fn restore(self, project_id: Option<&ProjectId>) -> Result<LabelGroup, PortError> {
        let id = LabelGroupId::new(self.id).map_err(PortError::rejected)?;
        let project = project_id.map(|own| own.as_str().to_owned());
        let mut group = LabelGroup::new(id.clone(), self.name, project, self.ordinal)
            .map_err(PortError::rejected)?;
        let label = |own: StoredLabel| {
            let label_id = CardLabelId::new(own.id).map_err(PortError::rejected)?;
            CardLabel::new(label_id, id.clone(), own.name, own.swatch).map_err(PortError::rejected)
        };
        group.set_labels(self.labels.into_iter().map(label).collect::<Result<_, _>>()?);
        Ok(group)
    }
}

/// Labels of a project in its repository, that the team shares, and the ones of every project in
/// the database of this computer.
pub struct SharedLabelGroupRepository {
    database: Database,
    files: ProjectFiles,
}

fn failed(error: &impl std::fmt::Display) -> PortError {
    PortError::Repository(format!("labels: {error}"))
}

fn general(conn: &Connection) -> Result<Vec<StoredGroup>, PortError> {
    let sql = "SELECT id, name, ordinal, labels_json FROM label_groups WHERE project_id IS NULL";
    let mut found = conn.prepare(sql).map_err(|e| failed(&e))?;
    let rows = found
        .query_map([], |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?, row.get::<_, String>(3)?)))
        .map_err(|e| failed(&e))?;
    rows.map(|row| {
        let (id, name, ordinal, labels) = row.map_err(|e| failed(&e))?;
        let labels = serde_json::from_str(&labels).map_err(|e| failed(&e))?;
        Ok(StoredGroup { id, name, ordinal, labels })
    })
    .collect()
}

impl SharedLabelGroupRepository {
    /// Creates the repository.
    #[must_use]
    pub const fn new(database: Database, files: ProjectFiles) -> Self {
        Self { database, files }
    }
}

#[async_trait::async_trait]
impl LabelGroupRepository for SharedLabelGroupRepository {
    async fn list_for_scope(
        &self,
        project_id: Option<&ProjectId>,
    ) -> Result<Vec<LabelGroup>, PortError> {
        let rows = self.database.run(general).await?;
        let mut groups: Vec<_> =
            rows.into_iter().map(|row| row.restore(None)).collect::<Result<_, _>>()?;
        if let Some(project_id) = project_id {
            let file: LabelsFile = self.files.read(project_id, LABELS_FILE).await?;
            for row in file.groups {
                groups.push(row.restore(Some(project_id))?);
            }
        }
        groups.sort_by(|one, two| {
            one.ordinal().cmp(&two.ordinal()).then_with(|| one.name().cmp(two.name()))
        });
        Ok(groups)
    }

    async fn upsert(&self, group: &LabelGroup) -> Result<(), PortError> {
        let row = StoredGroup::new(group);
        if let Some(project) = group.project_id() {
            let project_id = ProjectId::new(project).map_err(PortError::rejected)?;
            return self
                .files
                .change(&project_id, LABELS_FILE, |file: &mut LabelsFile| {
                    match file.groups.iter_mut().find(|own| own.id == row.id) {
                        Some(own) => *own = row,
                        None => file.groups.push(row),
                    }
                    Ok(())
                })
                .await;
        }
        let labels = serde_json::to_string(&row.labels).map_err(|e| failed(&e))?;
        self.database
            .run(move |conn| {
                conn.execute(
                    "INSERT OR REPLACE INTO label_groups (id, name, project_id, ordinal, labels_json)
                     VALUES (?1, ?2, NULL, ?3, ?4)",
                    params![row.id, row.name, row.ordinal, labels],
                )
                .map(|_| ())
                .map_err(|e| failed(&e))
            })
            .await
    }

    async fn delete(
        &self,
        id: &LabelGroupId,
        project_id: Option<&ProjectId>,
    ) -> Result<(), PortError> {
        let id = id.as_str().to_owned();
        let gone = if let Some(project_id) = project_id {
            self.files
                .change(project_id, LABELS_FILE, |file: &mut LabelsFile| {
                    let before = file.groups.len();
                    file.groups.retain(|own| own.id != id);
                    Ok(before != file.groups.len())
                })
                .await?
        } else {
            let sql = "DELETE FROM label_groups WHERE id = ?1 AND project_id IS NULL";
            let gone = move |conn: &Connection| conn.execute(sql, [id]).map_err(|e| failed(&e));
            self.database.run(gone).await? > 0
        };
        if gone { Ok(()) } else { Err(PortError::missing("label.not_found", "")) }
    }
}

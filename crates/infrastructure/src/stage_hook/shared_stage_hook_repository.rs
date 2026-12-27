//! [`SharedStageHookRepository`].

use std::sync::Arc;

use application::project::ports::TrustedCommands;
use application::shared::ports::PortError;
use application::stage_hook::ports::StageHookRepository;
use domain::{CardStage, HookTiming, ProjectId, StageHook, StageHookId};
use rusqlite::{Connection, params};

use super::stored_stage_hook::{StageHooksFile, StoredStageHook};
use crate::project::ProjectFiles;
use crate::shared::database::Database;

pub const STAGE_HOOKS_FILE: &str = "stage-hooks.json";

/// Hooks of a project in its repository, that the team shares, and the ones of every project in the
/// database of this computer.
pub struct SharedStageHookRepository {
    database: Database,
    files: ProjectFiles,
    trusted: Arc<dyn TrustedCommands>,
}

fn failed(error: &rusqlite::Error) -> PortError {
    PortError::Repository(format!("stage hooks: {error}"))
}

fn general(conn: &Connection) -> rusqlite::Result<Vec<StoredStageHook>> {
    let mut found = conn.prepare(
        "SELECT id, stage, timing, name, command, timeout_secs, fail_closed, enabled
         FROM stage_hooks WHERE project_id IS NULL ORDER BY name",
    )?;
    let rows = found.query_map([], |row| {
        Ok(StoredStageHook {
            id: row.get(0)?,
            stage: row.get(1)?,
            timing: row.get(2)?,
            name: row.get(3)?,
            command: row.get(4)?,
            timeout_secs: row.get(5)?,
            fail_closed: row.get(6)?,
            enabled: row.get(7)?,
        })
    })?;
    rows.collect()
}

impl SharedStageHookRepository {
    /// Creates the repository.
    #[must_use]
    pub const fn new(
        database: Database,
        files: ProjectFiles,
        trusted: Arc<dyn TrustedCommands>,
    ) -> Self {
        Self { database, files, trusted }
    }

    async fn of_project(&self, project_id: &ProjectId) -> Result<Vec<StageHook>, PortError> {
        let file: StageHooksFile = self.files.read(project_id, STAGE_HOOKS_FILE).await?;
        let commands: Vec<_> = file.hooks.iter().map(|own| own.command.clone()).collect();
        let trusted = self.trusted.are_trusted(project_id, &commands).await?;
        let rows = file.hooks.into_iter().zip(trusted);
        rows.map(|(row, trusted)| row.restore(Some(project_id), trusted)).collect()
    }
}

#[async_trait::async_trait]
impl StageHookRepository for SharedStageHookRepository {
    async fn list(
        &self,
        project_id: Option<&ProjectId>,
        stage: Option<CardStage>,
        timing: Option<HookTiming>,
    ) -> Result<Vec<StageHook>, PortError> {
        let rows = self.database.run(|conn| general(conn).map_err(|e| failed(&e))).await?;
        let mut hooks: Vec<_> =
            rows.into_iter().map(|row| row.restore(None, true)).collect::<Result<_, _>>()?;
        if let Some(project_id) = project_id {
            hooks.extend(self.of_project(project_id).await?);
        }
        hooks.retain(|own| {
            stage.is_none_or(|stage| own.stage() == stage)
                && timing.is_none_or(|timing| own.timing() == timing)
        });
        Ok(hooks)
    }

    async fn upsert(&self, hook: &StageHook) -> Result<(), PortError> {
        let row = StoredStageHook::new(hook);
        let Some(project) = hook.project_id() else {
            return self
                .database
                .run(move |conn| {
                    conn.execute(
                        "INSERT OR REPLACE INTO stage_hooks (id, project_id, stage, timing, name,
                             command, timeout_secs, fail_closed, enabled)
                         VALUES (?1, NULL, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
                        params![
                            row.id,
                            row.stage,
                            row.timing,
                            row.name,
                            row.command,
                            row.timeout_secs,
                            row.fail_closed,
                            row.enabled,
                        ],
                    )
                    .map(|_| ())
                    .map_err(|e| failed(&e))
                })
                .await;
        };
        let project_id = ProjectId::new(project).map_err(PortError::rejected)?;
        self.files
            .change(&project_id, STAGE_HOOKS_FILE, |file: &mut StageHooksFile| {
                match file.hooks.iter_mut().find(|own| own.id == row.id) {
                    Some(own) => *own = row,
                    None => file.hooks.push(row),
                }
                Ok(())
            })
            .await?;
        if hook.confirmed() {
            self.trusted.trust(&project_id, hook.command()).await?;
        }
        Ok(())
    }

    async fn delete(
        &self,
        project_id: Option<&ProjectId>,
        hook_id: &StageHookId,
    ) -> Result<(), PortError> {
        let id = hook_id.as_str().to_owned();
        let gone = if let Some(project_id) = project_id {
            self.files
                .change(project_id, STAGE_HOOKS_FILE, |file: &mut StageHooksFile| {
                    let before = file.hooks.len();
                    file.hooks.retain(|own| own.id != id);
                    Ok(before != file.hooks.len())
                })
                .await?
        } else {
            let sql = "DELETE FROM stage_hooks WHERE id = ?1 AND project_id IS NULL";
            let gone = move |conn: &Connection| conn.execute(sql, [id]).map_err(|e| failed(&e));
            self.database.run(gone).await? > 0
        };
        if gone { Ok(()) } else { Err(PortError::missing("stage_hook.not_found", "")) }
    }
}

//! [`FileProjectActionRepository`].

use std::collections::BTreeMap;
use std::path::PathBuf;
use std::sync::Arc;

use application::project::ports::TrustedCommands;
use application::project_action::ports::ProjectActionRepository;
use application::shared::ports::PortError;
use async_trait::async_trait;
use domain::{ActionOwner, ProjectAction, ProjectActionId, ProjectId};
use tokio::sync::Mutex;

use super::stored_project_action::{ActionsFile, StoredProjectAction};
use crate::project::ProjectFiles;
use crate::shared::safe_project_path::atomic_write;

/// In `.code`, for the team.
const TEAM_FILE: &str = "actions.json";
/// In the configuration folder, for the person.
const PERSON_FILE: &str = "project-actions.json";

/// The actions of the person, by project.
type PersonActions = BTreeMap<String, ActionsFile>;

/// Actions of the team in the repository, and the ones of the person on this computer.
pub struct FileProjectActionRepository {
    files: ProjectFiles,
    trusted: Arc<dyn TrustedCommands>,
    person: PathBuf,
    /// Held from the reading to the writing of a change.
    changing: Mutex<()>,
}

impl FileProjectActionRepository {
    /// Creates the repository.
    #[must_use]
    pub fn new(
        files: ProjectFiles,
        trusted: Arc<dyn TrustedCommands>,
        config_dir: &std::path::Path,
    ) -> Self {
        Self { files, trusted, person: config_dir.join(PERSON_FILE), changing: Mutex::default() }
    }

    async fn of_person(&self) -> Result<PersonActions, PortError> {
        match tokio::fs::read(&self.person).await {
            Ok(bytes) => serde_json::from_slice(&bytes)
                .map_err(|e| PortError::Repository(format!("parse {PERSON_FILE}: {e}"))),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(PersonActions::new()),
            Err(e) => Err(PortError::Repository(format!("read {PERSON_FILE}: {e}"))),
        }
    }

    async fn change_person(
        &self,
        project_id: &ProjectId,
        change: impl FnOnce(&mut ActionsFile) + Send,
    ) -> Result<(), PortError> {
        let _changing = self.changing.lock().await;
        let mut all = self.of_person().await?;
        change(all.entry(project_id.as_str().to_owned()).or_default());
        all.retain(|_, own| !own.actions.is_empty());
        let bytes = serde_json::to_vec_pretty(&all)
            .map_err(|e| PortError::Repository(format!("encode {PERSON_FILE}: {e}")))?;
        atomic_write(&self.person, &bytes).await
    }

    /// Removes an action where it is. A file without it stays as it was.
    async fn remove(
        &self,
        project_id: &ProjectId,
        owner: ActionOwner,
        id: &str,
    ) -> Result<(), PortError> {
        match owner {
            ActionOwner::Team => {
                let file: ActionsFile = self.files.read(project_id, TEAM_FILE).await?;
                if !file.has(id) {
                    return Ok(());
                }
                let remove = |file: &mut ActionsFile| {
                    file.remove(id);
                    Ok(())
                };
                self.files.change(project_id, TEAM_FILE, remove).await
            }
            ActionOwner::Person => {
                let all = self.of_person().await?;
                if !all.get(project_id.as_str()).is_some_and(|own| own.has(id)) {
                    return Ok(());
                }
                self.change_person(project_id, |own| own.remove(id)).await
            }
        }
    }
}

#[async_trait]
impl ProjectActionRepository for FileProjectActionRepository {
    async fn list(&self, project_id: &ProjectId) -> Result<Vec<ProjectAction>, PortError> {
        let team: ActionsFile = self.files.read(project_id, TEAM_FILE).await?;
        let commands: Vec<_> = team.actions.iter().map(|own| own.command.clone()).collect();
        let trusted = self.trusted.are_trusted(project_id, &commands).await?;
        let person = self.of_person().await?.remove(project_id.as_str()).unwrap_or_default();
        let team = team.actions.into_iter().zip(trusted);
        let team = team.map(|(own, trusted)| own.restore(ActionOwner::Team, trusted));
        let person = person.actions.into_iter().map(|own| own.restore(ActionOwner::Person, true));
        team.chain(person).collect()
    }

    async fn save(&self, project_id: &ProjectId, action: &ProjectAction) -> Result<(), PortError> {
        let row = StoredProjectAction::new(action);
        let other = match action.owner() {
            ActionOwner::Team => {
                let put = |file: &mut ActionsFile| {
                    file.put(row);
                    Ok(())
                };
                self.files.change(project_id, TEAM_FILE, put).await?;
                if action.trusted() {
                    self.trusted.trust(project_id, action.command()).await?;
                }
                ActionOwner::Person
            }
            ActionOwner::Person => {
                self.change_person(project_id, |own| own.put(row)).await?;
                ActionOwner::Team
            }
        };
        self.remove(project_id, other, action.id().as_str()).await
    }

    async fn delete(&self, project_id: &ProjectId, id: &ProjectActionId) -> Result<(), PortError> {
        self.remove(project_id, ActionOwner::Team, id.as_str()).await?;
        self.remove(project_id, ActionOwner::Person, id.as_str()).await
    }
}

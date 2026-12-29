//! File-backed [`StageAgentsRepository`].

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use application::agent_profile::ports::StageAgentsRepository;
use application::project::ports::ProjectRepository;
use application::shared::ports::PortError;
use domain::{
    AgentKindSlug, AgentProfileSlug, CardStage, ProjectId, StageAgentChoice, StageAgents,
};

use super::stage_agents_file_schema::{StageAgentsFile, StoredStageAgent};
use crate::shared::safe_project_path::{
    atomic_write, guard_persistence_file_path, resolve_safe_relative_path,
};
use crate::shared::stored_stage::stored_work_stage;

const FILE_NAME: &str = "stage-agents.json";
const PROJECT_FILE: &str = ".code/stage-agents.json";

/// Keeps the picks for every project in the configuration folder, and those of a project inside
/// it, so the team shares them.
pub struct FileStageAgentsRepository {
    config_dir: PathBuf,
    projects: Arc<dyn ProjectRepository>,
}

impl FileStageAgentsRepository {
    /// Creates the repository.
    #[must_use]
    pub fn new(config_dir: PathBuf, projects: Arc<dyn ProjectRepository>) -> Self {
        Self { config_dir, projects }
    }

    async fn path(&self, project_id: Option<&ProjectId>) -> Result<PathBuf, PortError> {
        let path = match project_id {
            None => self.config_dir.join(FILE_NAME),
            Some(id) => {
                let project = self.projects.find_by_id(id).await?;
                let project = project.ok_or_else(|| PortError::missing("project.not_found", ""))?;
                resolve_safe_relative_path(Path::new(project.path().as_str()), PROJECT_FILE)?
            }
        };
        guard_persistence_file_path(&path, "stage agents")?;
        Ok(path)
    }
}

#[async_trait::async_trait]
impl StageAgentsRepository for FileStageAgentsRepository {
    async fn load(&self, project_id: Option<&ProjectId>) -> Result<StageAgents, PortError> {
        let path = self.path(project_id).await?;
        let bytes = match tokio::fs::read(&path).await {
            Ok(bytes) => bytes,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(StageAgents::default()),
            Err(e) => return Err(PortError::Repository(format!("read {}: {e}", path.display()))),
        };
        let file: StageAgentsFile = serde_json::from_slice(&bytes)
            .map_err(|e| PortError::Repository(format!("parse {}: {e}", path.display())))?;
        restore(file)
    }

    async fn save(
        &self,
        project_id: Option<&ProjectId>,
        agents: &StageAgents,
    ) -> Result<(), PortError> {
        let bytes = serde_json::to_vec_pretty(&stored(agents))
            .map_err(|e| PortError::Repository(format!("encode stage agents: {e}")))?;
        atomic_write(&self.path(project_id).await?, &bytes).await
    }
}

fn restore(file: StageAgentsFile) -> Result<StageAgents, PortError> {
    let cli = |raw: Option<String>| {
        raw.map(AgentKindSlug::new).transpose().map_err(|e| PortError::Repository(e.to_string()))
    };
    let mut choices = BTreeMap::new();
    // A new name wins over the old one of the same stage.
    let mut stages: Vec<_> = file.stages.into_iter().collect();
    stages.sort_by_key(|(token, _)| CardStage::from_work_token(token).is_none());
    for (token, row) in stages {
        let stage = stored_work_stage(&token)
            .ok_or_else(|| PortError::Repository(format!("invalid stage: {token}")))?;
        let profile = row.profile.map(AgentProfileSlug::new).transpose();
        let profile = profile.map_err(|e| PortError::Repository(e.to_string()))?;
        let choice = StageAgentChoice { profile, provider: cli(row.provider)? };
        choices.entry(stage).or_insert(choice);
    }
    Ok(StageAgents::new(cli(file.default_provider)?, choices))
}

fn stored(agents: &StageAgents) -> StageAgentsFile {
    let cli = |slug: &AgentKindSlug| slug.as_str().to_owned();
    StageAgentsFile {
        default_provider: agents.default_provider().map(cli),
        stages: agents
            .choices()
            .iter()
            .map(|(stage, choice)| {
                let row = StoredStageAgent {
                    profile: choice.profile.as_ref().map(|slug| slug.as_str().to_owned()),
                    provider: choice.provider.as_ref().map(cli),
                };
                (stage.as_str().to_owned(), row)
            })
            .collect(),
    }
}

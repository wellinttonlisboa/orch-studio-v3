//! File-backed [`AgentQuestionRepository`].

use std::io::ErrorKind;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use orch_application::flow::ports::AgentQuestionRepository;
use orch_application::project::ports::ProjectRepository;
use orch_application::shared::ports::PortError;
use orch_domain::{
    AgentQuestion, AgentQuestionChoice, AgentQuestionId, AgentQuestionStatus, CardId, ProjectId,
};

use super::flow_file_schema::{StoredQuestion, StoredQuestionChoice};
use crate::shared::safe_project_path::{atomic_write, resolve_safe_relative_path};

const ORCH_DIR: &str = ".orch-v3";
const FLOW_DIR: &str = "flow";
const QUESTIONS_DIR: &str = "questions";

pub struct FileAgentQuestionRepository {
    projects: Arc<dyn ProjectRepository>,
}

impl FileAgentQuestionRepository {
    #[must_use]
    pub fn new(projects: Arc<dyn ProjectRepository>) -> Self {
        Self { projects }
    }

    fn storage_dir(project_root: &Path) -> PathBuf {
        project_root.join(ORCH_DIR).join(FLOW_DIR).join(QUESTIONS_DIR)
    }

    fn question_relative_path(id: &AgentQuestionId) -> String {
        format!("{ORCH_DIR}/{FLOW_DIR}/{QUESTIONS_DIR}/{}.json", id.as_str())
    }

    async fn resolve_question_path(
        &self,
        project_id: &ProjectId,
        id: &AgentQuestionId,
    ) -> Result<PathBuf, PortError> {
        let project = self
            .projects
            .find_by_id(project_id)
            .await?
            .ok_or_else(|| PortError::Repository("project not found".into()))?;
        resolve_safe_relative_path(
            Path::new(project.path().as_str()),
            &Self::question_relative_path(id),
        )
    }

    async fn resolve_storage_dir(&self, project_id: &ProjectId) -> Result<PathBuf, PortError> {
        let project = self
            .projects
            .find_by_id(project_id)
            .await?
            .ok_or_else(|| PortError::Repository("project not found".into()))?;
        Ok(Self::storage_dir(Path::new(project.path().as_str())))
    }

    fn from_row(row: StoredQuestion) -> Result<AgentQuestion, PortError> {
        let id = AgentQuestionId::new(row.id).map_err(|e| PortError::Repository(e.to_string()))?;
        let card_id = CardId::new(row.card_id).map_err(|e| PortError::Repository(e.to_string()))?;
        let status = AgentQuestionStatus::from_str_token(&row.status)
            .map_err(|e| PortError::Repository(e.to_string()))?;
        let choices = row
            .choices
            .into_iter()
            .map(|c| {
                AgentQuestionChoice::new(c.id, c.label)
                    .map_err(|e| PortError::Repository(e.to_string()))
            })
            .collect::<Result<Vec<_>, _>>()?;
        AgentQuestion::restore(orch_domain::AgentQuestionRecord {
            id,
            card_id,
            prompt: row.prompt,
            choices,
            answer: row.answer,
            blocking: row.blocking,
            status,
            created_at_unix_ms: row.created_at_unix_ms,
            updated_at_unix_ms: row.updated_at_unix_ms,
        })
        .map_err(|e| PortError::Repository(e.to_string()))
    }

    fn to_row(item: &AgentQuestion) -> StoredQuestion {
        StoredQuestion {
            id: item.id().as_str().to_owned(),
            card_id: item.card_id().as_str().to_owned(),
            prompt: item.prompt().to_owned(),
            choices: item
                .choices()
                .iter()
                .map(|c| StoredQuestionChoice {
                    id: c.id().to_owned(),
                    label: c.label().to_owned(),
                })
                .collect(),
            answer: item.answer().map(str::to_owned),
            blocking: item.blocking(),
            status: item.status().as_str().to_owned(),
            created_at_unix_ms: item.created_at_unix_ms(),
            updated_at_unix_ms: item.updated_at_unix_ms(),
        }
    }
}

#[async_trait::async_trait]
impl AgentQuestionRepository for FileAgentQuestionRepository {
    async fn list(&self, project_id: &ProjectId) -> Result<Vec<AgentQuestion>, PortError> {
        let dir = self.resolve_storage_dir(project_id).await?;
        let mut entries = match tokio::fs::read_dir(&dir).await {
            Ok(entries) => entries,
            Err(err) if err.kind() == ErrorKind::NotFound => return Ok(vec![]),
            Err(err) => return Err(PortError::Repository(err.to_string())),
        };
        let mut out = Vec::new();
        while let Some(entry) =
            entries.next_entry().await.map_err(|e| PortError::Repository(e.to_string()))?
        {
            let path = entry.path();
            if path.extension().is_none_or(|e| e != "json") {
                continue;
            }
            let bytes =
                tokio::fs::read(&path).await.map_err(|e| PortError::Repository(e.to_string()))?;
            let row: StoredQuestion =
                serde_json::from_slice(&bytes).map_err(|e| PortError::Repository(e.to_string()))?;
            out.push(Self::from_row(row)?);
        }
        Ok(out)
    }

    async fn find_by_id(
        &self,
        project_id: &ProjectId,
        id: &AgentQuestionId,
    ) -> Result<Option<AgentQuestion>, PortError> {
        let path = self.resolve_question_path(project_id, id).await?;
        if !path.is_file() {
            return Ok(None);
        }
        let bytes =
            tokio::fs::read(&path).await.map_err(|e| PortError::Repository(e.to_string()))?;
        let row: StoredQuestion =
            serde_json::from_slice(&bytes).map_err(|e| PortError::Repository(e.to_string()))?;
        Ok(Some(Self::from_row(row)?))
    }

    async fn save(&self, project_id: &ProjectId, item: &AgentQuestion) -> Result<(), PortError> {
        let path = self.resolve_question_path(project_id, item.id()).await?;
        if let Some(parent) = path.parent() {
            tokio::fs::create_dir_all(parent)
                .await
                .map_err(|e| PortError::Repository(format!("mkdir {}: {e}", parent.display())))?;
        }
        let row = Self::to_row(item);
        let bytes = serde_json::to_vec_pretty(&row)
            .map_err(|e| PortError::Repository(format!("encode question: {e}")))?;
        atomic_write(&path, &bytes).await
    }
}

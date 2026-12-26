//! File-backed [`AgentSessionRepository`].

use std::io::ErrorKind;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use orch_application::agent_session::ports::AgentSessionRepository;
use orch_application::project::ports::ProjectRepository;
use orch_application::shared::ports::PortError;
use orch_domain::{
    AgentSession, AgentSessionId, AgentSessionMessage, AgentSessionMessageRole, AgentSessionRecord,
    AgentSessionStatus, ProjectId,
};

use super::agent_session_file_schema::{StoredAgentSession, StoredAgentSessionMessage};
use crate::shared::safe_project_path::{atomic_write, resolve_safe_relative_path};

const ORCH_DIR: &str = ".orch-v3";
const SESSIONS_DIR: &str = "sessions";

pub struct FileAgentSessionRepository {
    projects: Arc<dyn ProjectRepository>,
}

impl FileAgentSessionRepository {
    #[must_use]
    pub fn new(projects: Arc<dyn ProjectRepository>) -> Self {
        Self { projects }
    }

    fn sessions_dir(project_root: &Path) -> PathBuf {
        project_root.join(ORCH_DIR).join(SESSIONS_DIR)
    }

    fn session_relative_path(id: &AgentSessionId) -> String {
        format!("{ORCH_DIR}/{SESSIONS_DIR}/{}.json", id.as_str())
    }

    async fn project_root(&self, project_id: &ProjectId) -> Result<PathBuf, PortError> {
        let project = self
            .projects
            .find_by_id(project_id)
            .await?
            .ok_or_else(|| PortError::Repository("project not found".into()))?;
        Ok(PathBuf::from(project.path().as_str()))
    }

    fn from_row(row: StoredAgentSession) -> Result<AgentSession, PortError> {
        let id = AgentSessionId::new(row.id).map_err(|e| PortError::Repository(e.to_string()))?;
        let project_id =
            ProjectId::new(row.project_id).map_err(|e| PortError::Repository(e.to_string()))?;
        let status = AgentSessionStatus::from_str_token(&row.status)
            .map_err(|e| PortError::Repository(e.to_string()))?;
        let messages = row
            .messages
            .into_iter()
            .map(|m| {
                let role = AgentSessionMessageRole::from_str_token(&m.role)
                    .map_err(|e| PortError::Repository(e.to_string()))?;
                AgentSessionMessage::new(role, m.content, m.created_at_unix_ms)
                    .map_err(|e| PortError::Repository(e.to_string()))
            })
            .collect::<Result<Vec<_>, _>>()?;
        AgentSession::restore(AgentSessionRecord {
            id,
            project_id,
            title: row.title,
            provider_slug: row.provider_slug,
            status,
            messages,
            created_at_unix_ms: row.created_at_unix_ms,
            updated_at_unix_ms: row.updated_at_unix_ms,
        })
        .map_err(|e| PortError::Repository(e.to_string()))
    }

    fn to_row(session: &AgentSession) -> StoredAgentSession {
        StoredAgentSession {
            id: session.id().as_str().to_owned(),
            project_id: session.project_id().as_str().to_owned(),
            title: session.title().to_owned(),
            provider_slug: session.provider_slug().to_owned(),
            status: session.status().as_str().to_owned(),
            messages: session
                .messages()
                .iter()
                .map(|m| StoredAgentSessionMessage {
                    role: m.role().as_str().to_owned(),
                    content: m.content().to_owned(),
                    created_at_unix_ms: m.created_at_unix_ms(),
                })
                .collect(),
            created_at_unix_ms: session.created_at_unix_ms(),
            updated_at_unix_ms: session.updated_at_unix_ms(),
        }
    }
}

#[async_trait::async_trait]
impl AgentSessionRepository for FileAgentSessionRepository {
    async fn list(&self, project_id: &ProjectId) -> Result<Vec<AgentSession>, PortError> {
        let root = self.project_root(project_id).await?;
        let dir = Self::sessions_dir(&root);
        if !dir.exists() {
            return Ok(Vec::new());
        }
        let mut out = Vec::new();
        for entry in
            std::fs::read_dir(&dir).map_err(|e| PortError::Io(format!("read sessions dir: {e}")))?
        {
            let entry = entry.map_err(|e| PortError::Io(format!("session dir entry: {e}")))?;
            let path = entry.path();
            if !path.is_file() {
                continue;
            }
            let bytes = std::fs::read(&path)
                .map_err(|e| PortError::Io(format!("read {}: {e}", path.display())))?;
            let row: StoredAgentSession = serde_json::from_slice(&bytes)
                .map_err(|e| PortError::Repository(format!("parse session: {e}")))?;
            if row.project_id != project_id.as_str() {
                continue;
            }
            out.push(Self::from_row(row)?);
        }
        out.sort_by_key(|s| std::cmp::Reverse(s.updated_at_unix_ms()));
        Ok(out)
    }

    async fn get(
        &self,
        project_id: &ProjectId,
        session_id: &AgentSessionId,
    ) -> Result<Option<AgentSession>, PortError> {
        let root = self.project_root(project_id).await?;
        let path = resolve_safe_relative_path(&root, &Self::session_relative_path(session_id))?;
        let bytes = match std::fs::read(&path) {
            Ok(bytes) => bytes,
            Err(err) if err.kind() == ErrorKind::NotFound => return Ok(None),
            Err(err) => return Err(PortError::Io(format!("read {}: {err}", path.display()))),
        };
        let row: StoredAgentSession = serde_json::from_slice(&bytes)
            .map_err(|e| PortError::Repository(format!("parse session: {e}")))?;
        if row.project_id != project_id.as_str() {
            return Ok(None);
        }
        Ok(Some(Self::from_row(row)?))
    }

    async fn save(&self, session: &AgentSession) -> Result<(), PortError> {
        let root = self.project_root(session.project_id()).await?;
        let path = resolve_safe_relative_path(&root, &Self::session_relative_path(session.id()))?;
        let bytes = serde_json::to_vec_pretty(&Self::to_row(session))
            .map_err(|e| PortError::Repository(format!("encode session: {e}")))?;
        atomic_write(&path, &bytes).await
    }

    async fn delete(
        &self,
        project_id: &ProjectId,
        session_id: &AgentSessionId,
    ) -> Result<(), PortError> {
        let root = self.project_root(project_id).await?;
        let path = resolve_safe_relative_path(&root, &Self::session_relative_path(session_id))?;
        match std::fs::remove_file(&path) {
            Ok(()) => Ok(()),
            Err(err) if err.kind() == ErrorKind::NotFound => Ok(()),
            Err(err) => Err(PortError::Io(format!("remove {}: {err}", path.display()))),
        }
    }

    async fn find_by_id(
        &self,
        session_id: &AgentSessionId,
    ) -> Result<Option<AgentSession>, PortError> {
        let projects = self.projects.list().await?;
        for project in projects {
            let project_id = project.id();
            if let Some(session) = self.get(project_id, session_id).await? {
                return Ok(Some(session));
            }
        }
        Ok(None)
    }
}

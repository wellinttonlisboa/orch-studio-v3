//! Opens a terminal where a person is.

use std::path::Path;

use domain::{Project, ProjectId, TerminalAction, TerminalPlace, TerminalSession};

use crate::agent_session::ports::AgentSessionRepository;
use crate::project::ports::{AdditionalRootRepository, ProjectRepository};
use crate::shared::ports::PortError;
use crate::terminal::ports::Terminals;
use crate::worktree::ports::WorktreeMetadataRepository;

/// Whose folder it opens in.
pub struct OpenTerminalQuery {
    /// Home, project, card, or conversation.
    pub place: TerminalPlace,
    /// The action of the project that will run there.
    pub action: Option<TerminalAction>,
}

/// Opens the shell of the person in the folder of a project, of a card, or of a conversation.
pub struct OpenTerminalHandler<'a> {
    projects: &'a dyn ProjectRepository,
    worktrees: &'a dyn WorktreeMetadataRepository,
    sessions: &'a dyn AgentSessionRepository,
    terminals: &'a dyn Terminals,
    additional_roots: &'a dyn AdditionalRootRepository,
}

impl<'a> OpenTerminalHandler<'a> {
    #[must_use]
    pub const fn new(
        projects: &'a dyn ProjectRepository,
        worktrees: &'a dyn WorktreeMetadataRepository,
        sessions: &'a dyn AgentSessionRepository,
        terminals: &'a dyn Terminals,
        additional_roots: &'a dyn AdditionalRootRepository,
    ) -> Self {
        Self { projects, worktrees, sessions, terminals, additional_roots }
    }

    pub async fn handle(&self, query: OpenTerminalQuery) -> Result<TerminalSession, PortError> {
        let folder = self.folder_of(&query.place).await?;
        let roots = self.read_only_roots(&query.place).await?;
        self.terminals.open(query.place, folder.as_deref(), query.action, &roots).await
    }

    async fn read_only_roots(&self, place: &TerminalPlace) -> Result<Vec<String>, PortError> {
        let Some(id) = place.project_id() else {
            return Ok(Vec::new());
        };
        if !matches!(place, TerminalPlace::Card(_, _)) {
            return Ok(Vec::new());
        }
        let project = self.project(id).await?;
        let roots = self.additional_roots.list(project.path()).await?;
        Ok(roots
            .into_iter()
            .filter(|root| !root.may_write())
            .map(|root| root.path().to_owned())
            .collect())
    }

    async fn folder_of(&self, place: &TerminalPlace) -> Result<Option<String>, PortError> {
        Ok(Some(match place {
            TerminalPlace::Home => return Ok(None),
            TerminalPlace::Project(id) => self.project(id).await?.path().as_str().to_owned(),
            TerminalPlace::Card(id, card_id) => {
                let project = self.project(id).await?;
                let root = Path::new(project.path().as_str());
                let worktree = self.worktrees.find_by_card(id, card_id).await?;
                // It may be gone from the disk, and the project is still a good place.
                let own = worktree.map(|own| root.join(own.path())).filter(|own| own.is_dir());
                own.as_deref().unwrap_or(root).to_string_lossy().into_owned()
            }
            TerminalPlace::Conversation(id, session_id) => {
                let project = self.project(id).await?;
                let session = self.sessions.get(id, session_id).await?;
                let session = session.ok_or_else(|| PortError::missing("session.not_found", ""))?;
                session.working_folder(project.path())
            }
        }))
    }

    async fn project(&self, id: &ProjectId) -> Result<Project, PortError> {
        let project = self.projects.find_by_id(id).await?;
        project.ok_or_else(|| PortError::missing("project.not_found", ""))
    }
}

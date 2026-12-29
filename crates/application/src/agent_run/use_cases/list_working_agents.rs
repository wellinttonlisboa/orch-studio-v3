//! Agents that work now, in every project.

use domain::{
    AgentItemKind, AgentRunOwner, AgentRunSnapshot, AgentRunStatus, Card, PermissionCeiling,
    Project,
};

use crate::agent_run::ports::{AgentRunExecutor, AgentRunRegistry};
use crate::agent_session::ports::AgentSessionRepository;
use crate::board::ports::BoardRepository;
use crate::project::ports::ProjectRepository;
use crate::shared::ports::PortError;
use crate::worktree::ports::WorktreeMetadataRepository;

/// An agent at work.
#[derive(Debug, Clone)]
pub struct WorkingAgent {
    /// Its run.
    pub run: AgentRunSnapshot,
    /// Id of the project.
    pub project_id: String,
    /// Name of the project.
    pub project_name: String,
    /// Name of the card or of the conversation.
    pub title: String,
    /// Whether it may change the files in the folder of the project itself.
    pub in_project_folder: bool,
    /// What it is doing now, as a stable code, when the last item tells it.
    pub doing: Option<String>,
}

/// Lists the agents that would stop with the app.
pub struct ListWorkingAgentsHandler<'a> {
    projects: &'a dyn ProjectRepository,
    runs: &'a dyn AgentRunRegistry,
    boards: &'a dyn BoardRepository,
    sessions: &'a dyn AgentSessionRepository,
    worktrees: &'a dyn WorktreeMetadataRepository,
    executor: &'a dyn AgentRunExecutor,
}

impl<'a> ListWorkingAgentsHandler<'a> {
    #[must_use]
    pub const fn new(
        projects: &'a dyn ProjectRepository,
        runs: &'a dyn AgentRunRegistry,
        boards: &'a dyn BoardRepository,
        sessions: &'a dyn AgentSessionRepository,
        worktrees: &'a dyn WorktreeMetadataRepository,
        executor: &'a dyn AgentRunExecutor,
    ) -> Self {
        Self { projects, runs, boards, sessions, worktrees, executor }
    }

    /// Oldest first.
    pub async fn handle(&self) -> Result<Vec<WorkingAgent>, PortError> {
        let mut working = Vec::new();
        for project in self.projects.list().await? {
            for run in self.runs.list_for_project(project.id()).await? {
                if run.status() == AgentRunStatus::Running {
                    // The work counts even when its name cannot be read.
                    let (title, in_project_folder) =
                        self.work(&project, &run).await.unwrap_or_default();
                    let doing = self.doing(&run).await;
                    working.push(WorkingAgent {
                        title,
                        in_project_folder,
                        doing,
                        project_id: project.id().as_str().to_owned(),
                        project_name: project.display_name().as_str().to_owned(),
                        run,
                    });
                }
            }
        }
        working.sort_by_key(|own| own.run.started_at_unix_ms());
        Ok(working)
    }

    /// Name of the work, and whether it may change the project itself.
    async fn work(
        &self,
        project: &Project,
        run: &AgentRunSnapshot,
    ) -> Result<(String, bool), PortError> {
        Ok(match run.owner() {
            AgentRunOwner::Card(id) => {
                let board = self.boards.load(project.id()).await?;
                let worktree = self.worktrees.find_by_card(project.id(), id).await?;
                (board.card(id).map_or("", Card::title).to_owned(), worktree.is_none())
            }
            AgentRunOwner::Conversation(id) => {
                let session = self.sessions.get(project.id(), id).await?;
                session.map_or_else(Default::default, |own| {
                    let writes = own.permission_ceiling() != PermissionCeiling::ReadOnly;
                    (own.title().to_owned(), own.copy().is_none() && writes)
                })
            }
        })
    }

    /// Code of the last thing the agent did, when it is a file read.
    async fn doing(&self, run: &AgentRunSnapshot) -> Option<String> {
        let live = self.executor.subscribe(run.id()).await.ok().flatten()?;
        let last = live.record.log.items.last()?;
        match last.kind {
            AgentItemKind::FileRead { .. } => Some("reading_files".to_owned()),
            _ => None,
        }
    }
}

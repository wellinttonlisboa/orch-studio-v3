//! [`ActivitySources`].

use std::sync::Arc;

use crate::agent_run::ports::{AgentRunExecutor, AgentRunRegistry};
use crate::agent_session::ports::AgentSessionRepository;
use crate::board::ports::BoardRepository;
use crate::project::ports::ProjectRepository;
use crate::worktree::ports::WorktreeMetadataRepository;

/// Ports that list the agents at work, for one activity publication.
pub struct ActivitySources {
    /// Registered projects.
    pub projects: Arc<dyn ProjectRepository>,
    /// Runs that are happening.
    pub runs: Arc<dyn AgentRunRegistry>,
    /// Boards of the projects.
    pub boards: Arc<dyn BoardRepository>,
    /// Conversations.
    pub sessions: Arc<dyn AgentSessionRepository>,
    /// Worktrees of the cards.
    pub worktrees: Arc<dyn WorktreeMetadataRepository>,
    /// Live runs, for what the agent is doing.
    pub executor: Arc<dyn AgentRunExecutor>,
}

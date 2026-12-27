//! [`AgentItem`].

use super::{AgentItemKind, AgentItemState};

/// One thing an agent said or did.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AgentItem {
    /// Unique inside its run.
    pub id: String,
    /// The subagent that did it, when it was not the agent itself.
    pub parent_id: Option<String>,
    /// What it is.
    pub kind: AgentItemKind,
    /// Where it stands.
    pub state: AgentItemState,
    /// What a command or a tool answered, cut to its end when it is long.
    pub output: String,
    /// When it was first heard of.
    pub started_at_unix_ms: u64,
    /// When it stopped being in progress.
    pub finished_at_unix_ms: Option<u64>,
}

//! [`MergeRequestSummary`].

use super::pipeline::PipelineState;

/// Where a merge request stands.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MergeRequestState {
    /// It waits.
    Open,
    /// Its changes are in the other branch.
    Merged,
    /// Somebody gave it up.
    Closed,
}

/// A person of the server.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HostPerson {
    /// Name.
    pub name: String,
    /// Handle, without the at sign.
    pub username: String,
}

/// Who agreed with a merge request.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Approvals {
    /// How many people did.
    pub given: u32,
    /// How many still have to. None on a server that does not ask for them.
    pub left: Option<u32>,
}

/// A merge request in a list.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MergeRequestSummary {
    /// Number that people call it by.
    pub number: u64,
    /// Title.
    pub title: String,
    /// Whether it is not ready yet.
    pub draft: bool,
    /// Where it stands.
    pub state: MergeRequestState,
    /// Branch it brings.
    pub source_branch: String,
    /// Branch it goes to.
    pub target_branch: String,
    /// Whether its branch lives in a copy of the project that belongs to somebody else.
    pub from_fork: bool,
    /// Who opened it.
    pub author: Option<HostPerson>,
    /// How its last pipeline is.
    pub pipeline: Option<PipelineState>,
    /// Who agreed.
    pub approvals: Approvals,
    /// Conversations that wait for an end.
    pub open_threads: u32,
    /// Whether it fights with the other branch.
    pub conflicts: bool,
    /// When it changed last.
    pub updated_at_unix_ms: i64,
}

impl MergeRequestState {
    /// Stable token.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Open => "open",
            Self::Merged => "merged",
            Self::Closed => "closed",
        }
    }
}

impl MergeRequestSummary {
    /// Whether it brings a branch of this very project. In a copy of somebody else, a branch with
    /// the same name is another one.
    #[must_use]
    pub fn brings(&self, branch: &str) -> bool {
        !self.from_fork && self.source_branch == branch
    }
}

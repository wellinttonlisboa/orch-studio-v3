//! Fields needed to restore an [`super::Initiative`].

use super::{
    ChildCard, ContractCheck, ExecutionPlan, InitiativeId, InitiativeNote, InitiativeStatus,
    InitiativeTitle, LinkedChangeset, SharedContract,
};

/// Stored initiative, rebuilt without running transitions.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InitiativeRestore {
    /// Id.
    pub id: InitiativeId,
    /// Title.
    pub title: InitiativeTitle,
    /// Workspace.
    pub workspace_id: String,
    /// Member projects, producer first.
    pub project_ids: Vec<String>,
    /// Prompt of the person.
    pub prompt: String,
    /// Status.
    pub status: InitiativeStatus,
    /// Shared contract artifacts.
    pub contracts: Vec<SharedContract>,
    /// Checks.
    pub checks: Vec<ContractCheck>,
    /// Plan, once drafted.
    pub plan: Option<ExecutionPlan>,
    /// Child cards.
    pub children: Vec<ChildCard>,
    /// Linked changeset.
    pub changeset: LinkedChangeset,
    /// Feedback of the last request for changes.
    pub feedback: Option<String>,
    /// Planning agent CLI.
    pub provider_slug: String,
    /// Created at, unix ms.
    pub created_at_unix_ms: u64,
    /// When the contract was approved.
    pub approved_at_unix_ms: Option<u64>,
    /// Registry commit shown on the running screen.
    pub registry_commit: Option<String>,
    /// Recorded facts, oldest first.
    pub notes: Vec<InitiativeNote>,
}

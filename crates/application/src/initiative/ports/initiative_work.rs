//! [`InitiativeWork`].

use async_trait::async_trait;
use domain::AdditionalRoot;

use crate::shared::ports::PortError;

/// Board cards, worktrees, and runs of an initiative.
#[async_trait]
pub trait InitiativeWork: Send + Sync {
    /// Creates a card on the project board.
    async fn create_card(
        &self,
        project_id: &str,
        title: &str,
        description: &str,
    ) -> Result<String, PortError>;

    /// Ensures the isolated worktree. Returns path and branch.
    async fn ensure_worktree(
        &self,
        project_id: &str,
        card_id: &str,
    ) -> Result<(String, String), PortError>;

    /// Starts the card run. `extra_roots` are producer worktrees mounted read-only.
    async fn start_run(
        &self,
        project_id: &str,
        card_id: &str,
        prompt: &str,
        provider_slug: &str,
        extra_roots: Vec<AdditionalRoot>,
    ) -> Result<String, PortError>;

    /// Stops a run. The worktree stays.
    async fn stop_run(&self, project_id: &str, run_id: &str) -> Result<(), PortError>;

    /// Whether the card finished its work.
    async fn card_done(&self, project_id: &str, card_id: &str) -> Result<bool, PortError>;

    /// Lines added and removed on the card worktree against its base.
    async fn line_counts(&self, project_id: &str, card_id: &str) -> Result<(u32, u32), PortError>;

    /// Short HEAD commit of the card worktree.
    async fn head_commit(&self, project_id: &str, card_id: &str) -> Result<String, PortError>;

    /// Removes the worktree.
    async fn remove_worktree(&self, project_id: &str, card_id: &str) -> Result<(), PortError>;

    /// Deletes the branch.
    async fn remove_branch(&self, project_id: &str, branch: &str) -> Result<(), PortError>;

    /// Deletes the card.
    async fn delete_card(&self, project_id: &str, card_id: &str) -> Result<(), PortError>;
}

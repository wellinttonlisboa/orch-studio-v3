//! [`CardWorktreeSpecRepository`] persists per-card worktree specs.

use orch_domain::{CardId, CardWorktreeSpec, ProjectId};

use crate::shared::ports::PortError;

/// Stores lazy/materialized [`CardWorktreeSpec`] records per project.
#[async_trait::async_trait]
pub trait CardWorktreeSpecRepository: Send + Sync {
    /// Lists all specs for a project.
    async fn list(&self, project_id: &ProjectId) -> Result<Vec<CardWorktreeSpec>, PortError>;

    /// Finds the spec for one card when present.
    async fn find_by_card(
        &self,
        project_id: &ProjectId,
        card_id: &CardId,
    ) -> Result<Option<CardWorktreeSpec>, PortError>;

    /// Persists or updates a spec.
    async fn save(&self, project_id: &ProjectId, spec: &CardWorktreeSpec) -> Result<(), PortError>;

    /// Removes spec metadata for a card.
    async fn delete(&self, project_id: &ProjectId, card_id: &CardId) -> Result<(), PortError>;
}

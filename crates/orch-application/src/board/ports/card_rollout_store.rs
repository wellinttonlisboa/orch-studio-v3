//! Outbound port for card rollout state under `.orch-v3/specs/<card>/`.

use async_trait::async_trait;
use orch_domain::{Card, CardRolloutRecord, ProjectId};

use crate::shared::ports::PortError;

/// Persists rollout JSON and generated release artifacts for a card.
#[async_trait]
pub trait CardRolloutStore: Send + Sync {
    /// Loads rollout state, bootstrapping defaults when missing.
    async fn load(
        &self,
        project_id: &ProjectId,
        card: &Card,
        spec_md: Option<&str>,
    ) -> Result<CardRolloutRecord, PortError>;

    /// Persists rollout state.
    async fn save(
        &self,
        project_id: &ProjectId,
        card: &Card,
        record: &CardRolloutRecord,
    ) -> Result<(), PortError>;

    /// Whether non-empty `release.md` exists for the card.
    async fn release_markdown_present(
        &self,
        project_id: &ProjectId,
        card: &Card,
    ) -> Result<bool, PortError>;

    /// Whether non-empty `postmortem.md` exists for the card.
    async fn postmortem_markdown_present(
        &self,
        project_id: &ProjectId,
        card: &Card,
    ) -> Result<bool, PortError>;

    /// Writes `release.md` and optional hotfix `postmortem.md`.
    async fn write_release_artifacts(
        &self,
        project_id: &ProjectId,
        card: &Card,
        record: &CardRolloutRecord,
        postmortem_summary: Option<&str>,
    ) -> Result<(), PortError>;
}

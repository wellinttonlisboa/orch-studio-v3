//! Output for [`super::handler::RecordCardDeploymentHandler`].

use orch_domain::CardRolloutRecord;

/// Updated rollout record after persisting a deployment.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RecordCardDeploymentOutput {
    /// Saved rollout aggregate.
    pub record: CardRolloutRecord,
}

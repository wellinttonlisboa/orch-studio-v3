//! [`CardRolloutPlannerSnapshot`] — rollout fields for reconciliation.

use super::card_rollout_record::CardRolloutRecord;

/// Minimal rollout snapshot consumed by the reconciliation planner.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct CardRolloutPlannerSnapshot {
    homolog_deployment_live: bool,
    homolog_promotion_ready: bool,
    production_release_ready: bool,
}

impl CardRolloutPlannerSnapshot {
    /// Builds a snapshot from a rollout record.
    #[must_use]
    pub fn from_record(record: &CardRolloutRecord) -> Self {
        Self {
            homolog_deployment_live: record.homolog_deployment_live(),
            homolog_promotion_ready: record.homolog_promotion_ready(),
            production_release_ready: record.production_release_ready(),
        }
    }

    /// Whether homolog deployment is deployed or verified.
    #[must_use]
    pub const fn homolog_deployment_live(&self) -> bool {
        self.homolog_deployment_live
    }

    /// Whether homolog checks allow promotion.
    #[must_use]
    pub const fn homolog_promotion_ready(&self) -> bool {
        self.homolog_promotion_ready
    }

    /// Whether production deploy is ready to close the release.
    #[must_use]
    pub const fn production_release_ready(&self) -> bool {
        self.production_release_ready
    }
}

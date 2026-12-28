//! [`PlanLimitsReader`].

use async_trait::async_trait;
use domain::PlanLimits;

use crate::shared::ports::PortError;

/// Asks each installed CLI for the limits of its plan. The login is the one of the CLI: no key
/// is asked for, and none is kept.
#[async_trait]
pub trait PlanLimitsReader: Send + Sync {
    /// Limits of each installed CLI. A recent answer may come again, unless it must be `fresh`.
    async fn read(&self, fresh: bool) -> Result<Vec<PlanLimits>, PortError>;
}

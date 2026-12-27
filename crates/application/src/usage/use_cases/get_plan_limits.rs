//! [`GetPlanLimitsHandler`].

use domain::PlanLimits;

use crate::shared::ports::PortError;
use crate::usage::ports::PlanLimitsReader;

/// Asks for the limits of the plans.
#[derive(Debug, Clone, Copy)]
pub struct GetPlanLimitsQuery {
    /// Whether a recent answer is not enough.
    pub fresh: bool,
}

/// Limits of the plan of each installed CLI.
pub struct GetPlanLimitsHandler<'a> {
    limits: &'a dyn PlanLimitsReader,
}

impl<'a> GetPlanLimitsHandler<'a> {
    /// Creates the handler.
    pub const fn new(limits: &'a dyn PlanLimitsReader) -> Self {
        Self { limits }
    }

    /// Runs the use case.
    pub async fn handle(&self, query: GetPlanLimitsQuery) -> Result<Vec<PlanLimits>, PortError> {
        self.limits.read(query.fresh).await
    }
}

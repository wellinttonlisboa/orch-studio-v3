//! How full the plan of a CLI is.

use domain::{PlanLimitsState, plan_is_above_queue};

use crate::shared::ports::PortError;
use crate::usage::ports::PlanLimitsReader;

/// Whether the plan of `provider` is above 90%. A plan that is not known does not hold a request.
pub async fn plan_is_full(
    limits: &dyn PlanLimitsReader,
    provider: &str,
) -> Result<bool, PortError> {
    let told = limits.read(false).await?;
    let Some(own) = told.into_iter().find(|own| own.provider == provider) else {
        return Ok(false);
    };
    match own.state {
        PlanLimitsState::Known(windows) => {
            Ok(plan_is_above_queue(windows.into_iter().map(|own| own.used_percent)))
        }
        PlanLimitsState::PaysByUse
        | PlanLimitsState::SignedOut
        | PlanLimitsState::NotTold
        | PlanLimitsState::Failed => Ok(false),
    }
}

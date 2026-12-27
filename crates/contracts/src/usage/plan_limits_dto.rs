use domain::{PlanLimits, PlanLimitsState};
use serde::Serialize;
use specta::Type;

use super::LimitWindowDto;

/// What is known about the limits of a plan.
#[derive(Debug, Clone, Copy, Serialize, Type)]
#[serde(rename_all = "snake_case")]
pub enum PlanLimitsStateDto {
    /// `windows` has them.
    Known,
    /// The person pays by use, with a key.
    PaysByUse,
    /// Nobody signed in to the CLI.
    SignedOut,
    /// The CLI has no way to tell.
    NotTold,
    /// The CLI did not answer.
    Failed,
}

/// Limits of the plan that a CLI works with.
#[derive(Debug, Clone, Serialize, Type)]
pub struct PlanLimitsDto {
    /// Slug of the CLI.
    pub provider: String,
    /// Name of the plan, in the words of the CLI.
    pub plan: Option<String>,
    /// What is known.
    pub state: PlanLimitsStateDto,
    /// Empty when they are not known.
    pub windows: Vec<LimitWindowDto>,
    /// When the CLI was asked.
    #[specta(type = f64)]
    pub checked_at_unix_ms: u64,
}

impl From<&PlanLimits> for PlanLimitsDto {
    fn from(value: &PlanLimits) -> Self {
        let (state, windows) = match &value.state {
            PlanLimitsState::Known(windows) => {
                (PlanLimitsStateDto::Known, windows.iter().map(LimitWindowDto::from).collect())
            }
            PlanLimitsState::PaysByUse => (PlanLimitsStateDto::PaysByUse, Vec::new()),
            PlanLimitsState::SignedOut => (PlanLimitsStateDto::SignedOut, Vec::new()),
            PlanLimitsState::NotTold => (PlanLimitsStateDto::NotTold, Vec::new()),
            PlanLimitsState::Failed => (PlanLimitsStateDto::Failed, Vec::new()),
        };
        Self {
            provider: value.provider.clone(),
            plan: value.plan.clone(),
            state,
            windows,
            checked_at_unix_ms: value.checked_at_unix_ms,
        }
    }
}

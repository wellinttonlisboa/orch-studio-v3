//! [`PlanLimits`].

use super::LimitWindow;

/// What is known about the limits of a plan.
#[derive(Debug, Clone, PartialEq)]
pub enum PlanLimitsState {
    /// What the CLI told.
    Known(Vec<LimitWindow>),
    /// The person pays by use, with a key of the API.
    PaysByUse,
    /// Nobody signed in to the CLI.
    SignedOut,
    /// The CLI has no way to tell.
    NotTold,
    /// The CLI did not answer.
    Failed,
}

/// Limits of the plan that a CLI works with, for the whole computer.
#[derive(Debug, Clone, PartialEq)]
pub struct PlanLimits {
    /// Slug of the CLI.
    pub provider: String,
    /// Name of the plan, in the words of the CLI.
    pub plan: Option<String>,
    /// What is known.
    pub state: PlanLimitsState,
    /// When the CLI was asked.
    pub checked_at_unix_ms: u64,
}

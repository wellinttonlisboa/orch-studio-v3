//! [`ToldLimits`].

use domain::{LimitWindow, LimitWindowKind, PlanLimitsState};

const SESSION_MINUTES: u32 = 5 * 60;
const WEEK_MINUTES: u32 = 7 * 24 * 60;

/// What a CLI answered.
#[derive(Debug, PartialEq)]
pub(super) struct ToldLimits {
    pub(super) plan: Option<String>,
    pub(super) state: PlanLimitsState,
}

impl ToldLimits {
    pub(super) const fn without_plan(state: PlanLimitsState) -> Self {
        Self { plan: None, state }
    }
}

/// A window by its length. One that is only of a model has its name.
pub(super) fn window(
    minutes: u32,
    model: Option<String>,
    used_percent: f64,
    resets_at_unix_ms: Option<u64>,
) -> LimitWindow {
    let kind = match (minutes, model) {
        (WEEK_MINUTES, Some(model)) => LimitWindowKind::WeekOfModel(model),
        (WEEK_MINUTES, None) => LimitWindowKind::Week,
        (SESSION_MINUTES, _) => LimitWindowKind::Session,
        (minutes, _) => LimitWindowKind::Other(minutes),
    };
    LimitWindow {
        kind,
        used_percent: used_percent.clamp(0.0, 100.0),
        resets_at_unix_ms,
        length_minutes: Some(minutes),
    }
}

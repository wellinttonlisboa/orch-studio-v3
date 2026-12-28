//! [`LimitWindow`].

/// What a limit covers.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LimitWindowKind {
    /// Some hours from the first message.
    Session,
    /// Seven days.
    Week,
    /// Seven days of one model.
    WeekOfModel(String),
    /// Extra credits of the month.
    Month,
    /// Everything of the month that the plan is paid by.
    Cycle,
    /// The part of that month for the models of the CLI itself.
    CycleOfOwnModels,
    /// The part of that month for the models of other companies.
    CycleOfOtherModels,
    /// Another length, in minutes.
    Other(u32),
}

/// How much of a limit was used, as the CLI tells.
#[derive(Debug, Clone, PartialEq)]
pub struct LimitWindow {
    /// What it covers.
    pub kind: LimitWindowKind,
    /// From 0 to 100.
    pub used_percent: f64,
    /// When it is whole again.
    pub resets_at_unix_ms: Option<u64>,
    /// How long it lasts, when it has a fixed length.
    pub length_minutes: Option<u32>,
}

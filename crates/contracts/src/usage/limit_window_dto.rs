use domain::{LimitWindow, LimitWindowKind};
use serde::Serialize;
use specta::Type;

/// What a limit covers.
#[derive(Debug, Clone, Copy, Serialize, Type)]
#[serde(rename_all = "snake_case")]
pub enum LimitWindowKindDto {
    /// Some hours from the first message.
    Session,
    /// Seven days.
    Week,
    /// Seven days of the model of `model`.
    WeekOfModel,
    /// Extra credits of the month.
    Month,
    /// Everything of the month that the plan is paid by.
    Cycle,
    /// The part of that month for the models of the CLI itself.
    CycleOfOwnModels,
    /// The part of that month for the models of other companies.
    CycleOfOtherModels,
    /// The length of `length_minutes`.
    Other,
}

/// How much of a limit was used.
#[derive(Debug, Clone, Serialize, Type)]
pub struct LimitWindowDto {
    /// What it covers.
    pub kind: LimitWindowKindDto,
    /// Only of the week of a model.
    pub model: Option<String>,
    /// From 0 to 100.
    pub used_percent: f64,
    /// When it is whole again.
    #[specta(type = Option<f64>)]
    pub resets_at_unix_ms: Option<u64>,
    /// None when it has no fixed length.
    pub length_minutes: Option<u32>,
}

impl From<&LimitWindow> for LimitWindowDto {
    fn from(value: &LimitWindow) -> Self {
        let (kind, model) = match &value.kind {
            LimitWindowKind::Session => (LimitWindowKindDto::Session, None),
            LimitWindowKind::Week => (LimitWindowKindDto::Week, None),
            LimitWindowKind::WeekOfModel(own) => (LimitWindowKindDto::WeekOfModel, Some(own)),
            LimitWindowKind::Month => (LimitWindowKindDto::Month, None),
            LimitWindowKind::Cycle => (LimitWindowKindDto::Cycle, None),
            LimitWindowKind::CycleOfOwnModels => (LimitWindowKindDto::CycleOfOwnModels, None),
            LimitWindowKind::CycleOfOtherModels => (LimitWindowKindDto::CycleOfOtherModels, None),
            LimitWindowKind::Other(_) => (LimitWindowKindDto::Other, None),
        };
        Self {
            kind,
            model: model.cloned(),
            used_percent: value.used_percent,
            resets_at_unix_ms: value.resets_at_unix_ms,
            length_minutes: value.length_minutes,
        }
    }
}

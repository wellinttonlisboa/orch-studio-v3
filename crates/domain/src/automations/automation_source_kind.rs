//! [`AutomationSourceKind`].

use super::automation_error::AutomationError;

/// Whether a run originated from an event trigger or scheduled routine.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum AutomationSourceKind {
    /// Fired from [`super::event_trigger::EventTrigger`].
    Trigger,
    /// Fired from [`super::scheduled_routine::ScheduledRoutine`].
    Routine,
}

impl AutomationSourceKind {
    /// Stable wire token.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Trigger => "trigger",
            Self::Routine => "routine",
        }
    }

    /// Parses a persistence token.
    pub fn from_str_token(raw: &str) -> Result<Self, AutomationError> {
        match raw {
            "trigger" => Ok(Self::Trigger),
            "routine" => Ok(Self::Routine),
            other => Err(AutomationError::InvalidToken(other.to_owned())),
        }
    }
}

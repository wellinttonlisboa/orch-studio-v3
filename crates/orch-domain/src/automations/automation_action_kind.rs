//! [`AutomationActionKind`].

use super::automation_error::AutomationError;

/// Side effect executed when a trigger or routine runs.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum AutomationActionKind {
    /// Runs global or project `orch doctor`.
    RunDoctor,
    /// Runs a configured verification gate loop.
    RunVerificationGate,
    /// Executes a shell command in project/card cwd.
    RunCommand,
    /// Writes a sprint digest journal note.
    CreateSprintDigest,
    /// Surfaces a needs-you attention item.
    NotifyNeedsYou,
}

impl AutomationActionKind {
    /// Stable snake_case wire token.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::RunDoctor => "run_doctor",
            Self::RunVerificationGate => "run_verification_gate",
            Self::RunCommand => "run_command",
            Self::CreateSprintDigest => "create_sprint_digest",
            Self::NotifyNeedsYou => "notify_needs_you",
        }
    }

    /// Parses an API / persistence token.
    pub fn from_str_token(raw: &str) -> Result<Self, AutomationError> {
        match raw {
            "run_doctor" => Ok(Self::RunDoctor),
            "run_verification_gate" => Ok(Self::RunVerificationGate),
            "run_command" => Ok(Self::RunCommand),
            "create_sprint_digest" => Ok(Self::CreateSprintDigest),
            "notify_needs_you" => Ok(Self::NotifyNeedsYou),
            other => Err(AutomationError::InvalidToken(other.to_owned())),
        }
    }
}

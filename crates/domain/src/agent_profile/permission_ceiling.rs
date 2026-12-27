//! [`PermissionCeiling`] caps agent write/autonomy in a workspace.

use super::error::AgentProfileError;

/// Maximum autonomy granted to an agent profile.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum PermissionCeiling {
    /// Read-only analysis and drafting.
    ReadOnly,
    /// May modify workspace files without extra approval.
    WorkspaceWrite,
    /// Sensitive actions require explicit human approval.
    ApprovalRequired,
}

impl PermissionCeiling {
    /// Stable API token.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::ReadOnly => "read_only",
            Self::WorkspaceWrite => "workspace_write",
            Self::ApprovalRequired => "approval_required",
        }
    }

    /// Parses a stable API token.
    pub fn from_str_token(raw: &str) -> Result<Self, AgentProfileError> {
        match raw {
            "read_only" => Ok(Self::ReadOnly),
            "workspace_write" => Ok(Self::WorkspaceWrite),
            "approval_required" => Ok(Self::ApprovalRequired),
            other => Err(AgentProfileError::InvalidPermissionCeiling(other.to_owned())),
        }
    }
}

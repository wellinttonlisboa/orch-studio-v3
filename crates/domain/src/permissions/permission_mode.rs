//! [`PermissionMode`] caps autonomous agent actions (aligned with [`crate::PermissionCeiling`].

use super::error::PermissionsError;

/// Maximum autonomy tier for an action or profile ceiling.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum PermissionMode {
    /// Read-only analysis.
    ReadOnly,
    /// May modify workspace files and run routine commands.
    WorkspaceWrite,
    /// Sensitive operations require interactive human approval.
    ApprovalRequired,
}

impl PermissionMode {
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
    pub fn from_str_token(raw: &str) -> Result<Self, PermissionsError> {
        match raw {
            "read_only" => Ok(Self::ReadOnly),
            "workspace_write" => Ok(Self::WorkspaceWrite),
            "approval_required" => Ok(Self::ApprovalRequired),
            other => Err(PermissionsError::InvalidPermissionMode(other.to_owned())),
        }
    }

    /// Converts a profile ceiling into the matching permission mode.
    #[must_use]
    pub const fn from_permission_ceiling(ceiling: crate::PermissionCeiling) -> Self {
        match ceiling {
            crate::PermissionCeiling::ReadOnly => Self::ReadOnly,
            crate::PermissionCeiling::WorkspaceWrite => Self::WorkspaceWrite,
            crate::PermissionCeiling::ApprovalRequired => Self::ApprovalRequired,
        }
    }
}

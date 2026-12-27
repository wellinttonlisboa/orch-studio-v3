//! [`RequestedAction`] classifies an agent operation for permission evaluation.

use super::error::PermissionsError;
use super::permission_mode::PermissionMode;

/// Kind of operation an agent wants to perform.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum RequestedActionKind {
    /// Write or delete a workspace file.
    FileWrite,
    /// Execute a shell command.
    ShellCommand,
    /// Push commits to a remote.
    GitPush,
    /// Merge a pull request.
    MergePr,
    /// Deploy or promote a release.
    DeployRelease,
    /// Read a stored secret value.
    SecretAccess,
}

impl RequestedActionKind {
    /// Stable API token.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::FileWrite => "file_write",
            Self::ShellCommand => "shell_command",
            Self::GitPush => "git_push",
            Self::MergePr => "merge_pr",
            Self::DeployRelease => "deploy_release",
            Self::SecretAccess => "secret_access",
        }
    }

    /// Parses a stable API token.
    pub fn from_str_token(raw: &str) -> Result<Self, PermissionsError> {
        match raw {
            "file_write" => Ok(Self::FileWrite),
            "shell_command" => Ok(Self::ShellCommand),
            "git_push" => Ok(Self::GitPush),
            "merge_pr" => Ok(Self::MergePr),
            "deploy_release" => Ok(Self::DeployRelease),
            "secret_access" => Ok(Self::SecretAccess),
            other => Err(PermissionsError::InvalidRequestedAction(other.to_owned())),
        }
    }

    /// Minimum autonomous [`PermissionMode`] before interactive approval is required.
    #[must_use]
    pub const fn required_autonomous_mode(self) -> PermissionMode {
        match self {
            Self::FileWrite | Self::ShellCommand | Self::GitPush => PermissionMode::WorkspaceWrite,
            Self::MergePr | Self::DeployRelease | Self::SecretAccess => {
                PermissionMode::ApprovalRequired
            }
        }
    }

    /// Whether this action always requires an interactive approval gate (layer 2).
    #[must_use]
    pub const fn always_interactive(self) -> bool {
        matches!(self, Self::MergePr | Self::DeployRelease | Self::SecretAccess)
    }
}

/// Concrete requested operation with human-readable target context.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RequestedAction {
    kind: RequestedActionKind,
    target: String,
    command_or_detail: Option<String>,
    risk_rationale: String,
}

impl RequestedAction {
    /// Creates a requested action with rationale shown in the approval UI.
    #[must_use]
    pub fn new(
        kind: RequestedActionKind,
        target: impl Into<String>,
        command_or_detail: Option<String>,
        risk_rationale: impl Into<String>,
    ) -> Self {
        Self {
            kind,
            target: target.into(),
            command_or_detail,
            risk_rationale: risk_rationale.into(),
        }
    }

    /// Action kind.
    #[must_use]
    pub const fn kind(&self) -> RequestedActionKind {
        self.kind
    }

    /// Primary target (path, PR URL, secret ref, …).
    #[must_use]
    pub fn target(&self) -> &str {
        &self.target
    }

    /// Optional shell command or supplemental detail.
    #[must_use]
    pub fn command_or_detail(&self) -> Option<&str> {
        self.command_or_detail.as_deref()
    }

    /// Why approval may be required.
    #[must_use]
    pub fn risk_rationale(&self) -> &str {
        &self.risk_rationale
    }
}

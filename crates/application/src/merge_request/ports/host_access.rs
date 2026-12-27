//! [`HostAccess`].

use std::fmt;

use domain::HostedProject;

/// How the server knows the person.
#[derive(Clone, PartialEq, Eq)]
pub enum HostLogin {
    /// Through the command line of the server, that keeps its own sign-in.
    Cli,
    /// With a key of the vault.
    Key(String),
}

/// Which project to ask about, and as whom.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HostAccess {
    /// The project.
    pub project: HostedProject,
    /// As whom.
    pub login: HostLogin,
}

impl fmt::Debug for HostLogin {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Cli => "Cli",
            Self::Key(_) => "Key([REDACTED])",
        })
    }
}

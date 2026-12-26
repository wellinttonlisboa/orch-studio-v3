//! [`McpSignInState`].

/// Where a sign-in stands.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum McpSignInState {
    /// Waits for the person in the browser.
    Waiting,
    /// The browser came back; the service is being asked for access.
    Checking,
    /// Signed in.
    Done,
    /// The person gave up, or started again.
    Cancelled,
    /// It did not finish; holds what the service said, untranslated.
    Failed(String),
}

impl McpSignInState {
    /// Stable API token.
    #[must_use]
    pub const fn as_str(&self) -> &'static str {
        match self {
            Self::Waiting => "waiting",
            Self::Checking => "checking",
            Self::Done => "done",
            Self::Cancelled => "cancelled",
            Self::Failed(_) => "failed",
        }
    }

    /// What the service said about a failure.
    #[must_use]
    pub fn detail(&self) -> Option<&str> {
        match self {
            Self::Failed(detail) => Some(detail.as_str()).filter(|text| !text.is_empty()),
            _ => None,
        }
    }
}

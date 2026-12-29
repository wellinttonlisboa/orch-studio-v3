//! [`MergeSide`].

/// Who made a change.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MergeSide {
    /// The folder of the project.
    Project,
    /// The conversation, in its copy.
    Conversation,
}

impl MergeSide {
    /// Stable API token.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Project => "project",
            Self::Conversation => "conversation",
        }
    }
}

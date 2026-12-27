//! [`DiffLine`].

/// One line of a change.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DiffLine {
    /// Added, removed, or around them.
    pub kind: DiffLineKind,
    /// Number in the file, when the CLI tells where the change is.
    pub number: Option<u32>,
    /// Text without the sign.
    pub text: String,
}

/// What happened to a line.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DiffLineKind {
    /// Same as before.
    Context,
    /// New.
    Added,
    /// Gone.
    Removed,
}

impl DiffLineKind {
    /// Stable token.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Context => "context",
            Self::Added => "added",
            Self::Removed => "removed",
        }
    }
}

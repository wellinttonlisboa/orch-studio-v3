//! [`ReviewThread`].

/// Line of the code that a conversation is about.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ThreadPlace {
    /// File.
    pub path: String,
    /// The number of the line before the change.
    pub old_line: Option<u32>,
    /// The number of the line now.
    pub new_line: Option<u32>,
}

/// Something that a person wrote in a review.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReviewNote {
    /// Who.
    pub author: String,
    /// The text, as it was written.
    pub text: String,
    /// When.
    pub written_at_unix_ms: i64,
}

/// A conversation of a review.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReviewThread {
    /// Its id there.
    pub id: String,
    /// None for one about the whole merge request.
    pub place: Option<ThreadPlace>,
    /// Whether it can be marked as solved. A loose comment cannot.
    pub resolvable: bool,
    /// Whether it was.
    pub resolved: bool,
    /// What was written, first written first.
    pub notes: Vec<ReviewNote>,
}

impl ReviewThread {
    /// Whether it still waits for something.
    #[must_use]
    pub const fn waits(&self) -> bool {
        self.resolvable && !self.resolved
    }
}

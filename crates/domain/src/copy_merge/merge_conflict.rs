//! [`MergeConflict`].

/// Lines that both sides changed, each in its way.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MergeConflict {
    /// Told from what the sides have: when one of them changes, it is another conflict.
    pub id: String,
    /// The first of its lines in the project.
    pub line: usize,
    /// How they were when the copy was made.
    pub before: String,
    /// How they are in the project.
    pub project: String,
    /// How they are in the copy.
    pub conversation: String,
}

//! [`TextPiece`].

use super::merge_conflict::MergeConflict;

/// A piece of a file that two sides changed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TextPiece {
    /// Whole lines that need nobody.
    Settled(String),
    /// Lines that somebody has to decide.
    Conflict(MergeConflict),
}

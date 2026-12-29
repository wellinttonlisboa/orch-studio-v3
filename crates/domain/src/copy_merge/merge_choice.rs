//! [`MergeChoice`].

use super::merge_answer::MergeAnswer;

/// What a person decided about a conflict.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MergeChoice {
    /// Their own answer.
    Own(MergeAnswer),
    /// What the agent proposed.
    Proposed,
}

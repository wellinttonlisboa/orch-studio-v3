//! [`MergeProposal`].

use super::merge_answer::MergeAnswer;

/// How an agent would end a conflict. It counts only when a person takes it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MergeProposal {
    /// The answer.
    pub answer: MergeAnswer,
    /// Its reason, in the words of the agent.
    pub why: String,
}

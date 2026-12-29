//! [`MergeAnswer`].

use super::merge_conflict::MergeConflict;
use super::merge_side::MergeSide;

/// How a conflict ends.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MergeAnswer {
    /// As one of the sides has it.
    Side(MergeSide),
    /// First the lines of the project, then the ones of the conversation.
    Both,
    /// With other lines.
    Text(String),
}

impl MergeAnswer {
    /// The lines that stay, each with its end.
    #[must_use]
    pub fn lines(&self, conflict: &MergeConflict) -> String {
        match self {
            Self::Side(MergeSide::Project) => conflict.project.clone(),
            Self::Side(MergeSide::Conversation) => conflict.conversation.clone(),
            Self::Both => whole_lines(&conflict.project) + &conflict.conversation,
            Self::Text(text) => whole_lines(text),
        }
    }
}

/// Without it the next line of the file would go on in the last one of these.
fn whole_lines(text: &str) -> String {
    let end = if text.is_empty() || text.ends_with('\n') { "" } else { "\n" };
    format!("{text}{end}")
}

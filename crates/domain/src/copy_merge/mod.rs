//! Joining the work of a separate copy with a project that changed meanwhile.

mod conflicted_file;
mod merge_answer;
mod merge_choice;
mod merge_conflict;
mod merge_proposal;
mod merge_question;
mod merge_side;
mod merge_work;
mod merged_text;
mod text_piece;

pub use conflicted_file::{ConflictedFile, FileConflict};
pub use merge_answer::MergeAnswer;
pub use merge_choice::MergeChoice;
pub use merge_conflict::MergeConflict;
pub use merge_proposal::MergeProposal;
pub use merge_question::{MERGE_BLOCK, MergeQuestion, merge_question};
pub use merge_side::MergeSide;
pub use merge_work::MergeWork;
pub use merged_text::merged_text;
pub use text_piece::TextPiece;

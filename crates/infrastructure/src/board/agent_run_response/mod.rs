//! Parses agent CLI stdout into structured outcomes.

mod artifact_blocks;
mod questions_block;

pub use artifact_blocks::parse_artifact_blocks;
pub use questions_block::parse_questions_blocks;

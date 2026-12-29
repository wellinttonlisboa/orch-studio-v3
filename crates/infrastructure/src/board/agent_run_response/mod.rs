//! Parses agent CLI stdout into structured outcomes.

mod artifact_blocks;
mod check_block;
mod findings_block;
mod questions_block;

pub use artifact_blocks::parse_artifact_blocks;
pub use check_block::parse_check_block;
pub use findings_block::parse_findings_block;
pub use questions_block::parse_questions_blocks;

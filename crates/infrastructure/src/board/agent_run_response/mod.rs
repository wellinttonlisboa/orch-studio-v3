//! Parses agent CLI stdout into structured outcomes.

mod artifact_blocks;
mod claude_json_response;
mod questions_block;

pub use artifact_blocks::parse_artifact_blocks;
pub use claude_json_response::parse_claude_json_response;
pub use questions_block::parse_questions_blocks;

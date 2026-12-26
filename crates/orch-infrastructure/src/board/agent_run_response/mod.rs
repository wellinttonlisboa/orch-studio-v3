//! Parses agent CLI stdout into structured outcomes.

mod claude_json_response;
mod orch_artifact_blocks;
mod orch_questions_block;

pub use claude_json_response::parse_claude_json_response;
pub use orch_artifact_blocks::parse_orch_artifact_blocks;
pub use orch_questions_block::parse_orch_questions_blocks;

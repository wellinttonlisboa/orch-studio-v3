//! Provider-specific steering file writers.

mod claude_code;
mod cursor_cli;
mod gemini_cli;
mod kiro;
pub(super) mod managed_file;

pub use claude_code::ClaudeCodeRuleSynchronizer;
pub use cursor_cli::CursorCliRuleSynchronizer;
pub use gemini_cli::GeminiCliRuleSynchronizer;
pub use kiro::KiroRuleSynchronizer;

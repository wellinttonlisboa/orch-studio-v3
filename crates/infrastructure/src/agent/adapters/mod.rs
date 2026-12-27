//! Agent adapters.
mod claude_code;
mod codex_cli;
mod cursor_cli;
mod gemini_cli;
mod generic;
mod kiro;
mod open_code;

pub use claude_code::ClaudeCodeAdapter;
pub use codex_cli::CodexCliAdapter;
pub use cursor_cli::CursorCliAdapter;
pub use gemini_cli::GeminiCliAdapter;
pub use generic::GenericAdapter;
pub use kiro::KiroAdapter;
pub use open_code::OpenCodeAdapter;

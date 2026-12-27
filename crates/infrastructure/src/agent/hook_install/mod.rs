//! Provider-native hook installers.

mod claude_code_hooks;
mod gemini_cli_hooks;
mod kiro_hooks;
mod managed_hooks;

pub use claude_code_hooks::ClaudeCodeHookInstaller;
pub use gemini_cli_hooks::GeminiCliHookInstaller;
pub use kiro_hooks::KiroHookInstaller;

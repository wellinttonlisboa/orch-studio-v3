//! Runs provider CLIs without a terminal: one file per provider, no central match on slugs.

mod claude_code;
mod codex_cli;
mod cursor_cli;
mod gemini_cli;
mod generic;
mod headless_cli;
mod headless_clis;
mod headless_invocation;
mod kiro;
mod mcp_entry;
mod open_code;
mod run_files;

pub use headless_cli::HeadlessCli;
pub use headless_clis::HeadlessClis;
pub use headless_invocation::HeadlessInvocation;
pub use run_files::RunFiles;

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
mod open_code;

pub use headless_cli::HeadlessCli;
pub use headless_clis::HeadlessClis;
pub use headless_invocation::HeadlessInvocation;

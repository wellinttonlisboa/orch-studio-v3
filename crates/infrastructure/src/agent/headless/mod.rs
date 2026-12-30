//! Runs provider CLIs without a terminal: one file per provider, no central match on slugs.

mod agent_commands;
mod claude_code;
mod claude_sessions;
mod codex_cli;
mod cursor_cli;
mod gemini_cli;
mod generic;
mod headless_cli;
mod headless_clis;
mod headless_invocation;
mod installed_agent_commands;
mod kiro;
mod mcp_entry;
mod mounted_roots;
mod open_code;
mod run_files;

pub use agent_commands::{AgentCommand, AgentCommands};
pub use headless_cli::{Conversation, HeadlessCli, Workplace};
pub use headless_clis::HeadlessClis;
pub use headless_invocation::HeadlessInvocation;
pub use installed_agent_commands::InstalledAgentCommands;
pub use run_files::RunFiles;

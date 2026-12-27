//! What the CLIs keep on this computer of the work of the person.

mod claude_code_log;
mod codex_log;
mod counted_answer;
mod history_folders;
mod history_store;
mod local_cli_history;
#[cfg(test)]
mod local_cli_history_test;
mod log_format;
mod log_part;

pub use history_folders::HistoryFolders;
pub use local_cli_history::LocalCliHistory;

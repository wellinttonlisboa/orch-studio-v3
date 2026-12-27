//! System adapters.

mod linked_terminal_command;
mod search_path_programs;
mod shell_path;
mod system_clock;

pub use linked_terminal_command::LinkedTerminalCommand;
pub use search_path_programs::SearchPathPrograms;
pub use system_clock::SystemClock;

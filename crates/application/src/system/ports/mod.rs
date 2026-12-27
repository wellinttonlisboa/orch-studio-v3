//! System outbound ports.

mod local_programs;
mod terminal_command;

pub use local_programs::LocalPrograms;
pub use terminal_command::{TerminalCommand, TerminalView};

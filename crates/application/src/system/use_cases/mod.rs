//! System use cases.

pub mod get_system_health;
mod get_terminal_command;
mod install_terminal_command;
mod remove_terminal_command;

pub use get_terminal_command::*;
pub use install_terminal_command::*;
pub use remove_terminal_command::*;

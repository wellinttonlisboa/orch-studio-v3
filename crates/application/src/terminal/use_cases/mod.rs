//! What a person does with terminals.

mod close_card_terminals;
mod close_terminal;
mod follow_terminal;
mod list_terminals;
mod open_terminal;
mod resize_terminal;
mod write_terminal_input;

pub use close_card_terminals::{CloseCardTerminalsHandler, CloseCardTerminalsQuery};
pub use close_terminal::CloseTerminalHandler;
pub use follow_terminal::FollowTerminalHandler;
pub use list_terminals::ListTerminalsHandler;
pub use open_terminal::{OpenTerminalHandler, OpenTerminalQuery};
pub use resize_terminal::{ResizeTerminalHandler, ResizeTerminalQuery};
pub use write_terminal_input::{WriteTerminalInputHandler, WriteTerminalInputQuery};

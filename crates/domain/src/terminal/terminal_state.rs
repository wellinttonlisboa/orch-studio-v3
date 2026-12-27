//! [`TerminalState`].

/// What happens in a terminal.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TerminalState {
    /// The shell waits for a command.
    Idle,
    /// A program works, with the name to show for it.
    Running(String),
    /// The shell ended, with its code when the system tells it.
    Ended(Option<u32>),
}

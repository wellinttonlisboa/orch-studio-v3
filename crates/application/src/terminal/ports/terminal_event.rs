//! [`TerminalEvent`].

/// What a terminal tells to who follows it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TerminalEvent {
    /// It wrote something. The bytes may stop in the middle of a character.
    Output(Vec<u8>),
    /// Its shell ended.
    Ended,
}

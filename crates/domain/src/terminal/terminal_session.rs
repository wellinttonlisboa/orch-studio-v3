//! [`TerminalSession`].

use super::{TerminalAction, TerminalPlace, TerminalSessionId};

/// A terminal that a person opened.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TerminalSession {
    /// Its id, until the app closes.
    pub id: TerminalSessionId,
    /// Whose folder it opened in.
    pub place: TerminalPlace,
    /// That folder.
    pub folder: String,
    /// Name of the shell, such as `zsh`.
    pub shell: String,
    /// What it was opened for, when it was for an action of the project.
    pub action: Option<TerminalAction>,
}

//! [`TerminalAction`].

use crate::project_action::ProjectActionId;

/// The action of a project that a terminal was opened for.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TerminalAction {
    /// Its id.
    pub id: ProjectActionId,
    /// Its name when it began.
    pub name: String,
}

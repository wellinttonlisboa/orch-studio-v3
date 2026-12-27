//! The action that a terminal was opened for.

use domain::TerminalAction;
use serde::{Deserialize, Serialize};
use specta::Type;

/// An action of the project, as it was when the terminal opened.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct TerminalActionDto {
    /// Its id.
    pub id: String,
    /// Its name.
    pub name: String,
}

impl From<TerminalAction> for TerminalActionDto {
    fn from(own: TerminalAction) -> Self {
        Self { id: own.id.as_str().to_owned(), name: own.name }
    }
}

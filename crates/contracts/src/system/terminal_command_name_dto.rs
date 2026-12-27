//! Terminal command name DTO.

use serde::{Deserialize, Serialize};
use specta::Type;

/// Name to install the command by.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct TerminalCommandNameDto {
    /// Lowercase letters, digits, `-` and `_`.
    pub name: String,
}

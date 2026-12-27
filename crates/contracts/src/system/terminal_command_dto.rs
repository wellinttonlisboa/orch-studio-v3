//! Terminal command DTO.

use application::system::use_cases::TerminalCommandStatus;
use serde::{Deserialize, Serialize};
use specta::Type;

/// How the command of Code Studio stands in the terminal.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct TerminalCommandDto {
    /// Name that it has, or would have.
    pub name: String,
    /// `unsupported`, `not_installed`, `name_taken`, `off_path` or `ready`.
    pub state: String,
    /// Where it is, or would be.
    pub place: String,
    /// Program that already has the name.
    pub other_program: Option<String>,
    /// Line that makes the terminal find it.
    pub path_line: String,
    /// Version of Code Studio.
    pub version: String,
}

impl From<TerminalCommandStatus> for TerminalCommandDto {
    fn from(value: TerminalCommandStatus) -> Self {
        Self {
            name: value.name.as_str().to_owned(),
            state: value.state.as_str().to_owned(),
            place: value.place,
            other_program: value.other_program,
            path_line: value.path_line,
            version: value.version,
        }
    }
}

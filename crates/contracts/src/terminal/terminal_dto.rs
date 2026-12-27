//! Terminal DTO.

use domain::{OpenTerminal, TerminalState};
use serde::{Deserialize, Serialize};
use specta::Type;

use super::{TerminalActionDto, TerminalPlaceDto};

/// A terminal, and what happens in it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct TerminalDto {
    /// Terminal id.
    pub id: String,
    /// Whose folder it opened in.
    pub place: TerminalPlaceDto,
    /// That folder.
    pub folder: String,
    /// Name of the shell.
    pub shell: String,
    /// The action of the project that it was opened for.
    pub action: Option<TerminalActionDto>,
    /// The program that works in it.
    pub program: Option<String>,
    /// Whether its shell ended.
    pub ended: bool,
    /// The code of the shell that ended.
    pub exit_code: Option<u32>,
}

impl From<OpenTerminal> for TerminalDto {
    fn from(OpenTerminal { session, state }: OpenTerminal) -> Self {
        let (program, ended, exit_code) = match state {
            TerminalState::Idle => (None, false, None),
            TerminalState::Running(program) => (Some(program), false, None),
            TerminalState::Ended(code) => (None, true, code),
        };
        Self {
            id: session.id.as_str().to_owned(),
            place: session.place.into(),
            folder: session.folder,
            shell: session.shell,
            action: session.action.map(Into::into),
            program,
            ended,
            exit_code,
        }
    }
}

//! Initiative note on the wire.

use domain::InitiativeNote;
use serde::{Deserialize, Serialize};
use specta::Type;

/// One recorded fact of an initiative.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct InitiativeNoteDto {
    /// When it happened.
    #[specta(type = f64)]
    pub at_unix_ms: u64,
    /// Activity code.
    pub code: String,
    /// What the code mentions.
    pub subject: String,
}

impl From<&InitiativeNote> for InitiativeNoteDto {
    fn from(value: &InitiativeNote) -> Self {
        Self {
            at_unix_ms: value.at_unix_ms(),
            code: value.code().to_owned(),
            subject: value.subject().to_owned(),
        }
    }
}

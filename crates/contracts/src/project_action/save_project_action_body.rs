//! What a person wrote in an action.

use serde::{Deserialize, Serialize};
use specta::Type;

/// An action to create or to change.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
#[allow(missing_docs)]
pub struct SaveProjectActionBody {
    pub owner: String,
    pub name: String,
    pub command: String,
    pub icon: String,
    pub shortcut: Option<u8>,
    pub main: bool,
    pub on_new_copy: bool,
}

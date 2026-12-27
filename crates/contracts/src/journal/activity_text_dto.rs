//! [`ActivityTextDto`].

use std::collections::BTreeMap;

use domain::ActivityText;
use serde::{Deserialize, Serialize};
use specta::Type;

/// Words shown as they are, or a message that the screen translates.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum ActivityTextDto {
    /// Words of a person or of a program.
    Written {
        /// The words.
        text: String,
    },
    /// A message of the app.
    Message {
        /// Which message.
        code: String,
        /// Names and numbers it mentions.
        values: BTreeMap<String, String>,
    },
}

impl From<&ActivityText> for ActivityTextDto {
    fn from(text: &ActivityText) -> Self {
        match text {
            ActivityText::Written(words) => Self::Written { text: words.clone() },
            ActivityText::Message { code, values } => {
                Self::Message { code: code.clone(), values: values.clone() }
            }
        }
    }
}

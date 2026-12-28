//! [`FoundKnowledgeDto`].

use application::knowledge::use_cases::FoundKnowledge;
use serde::{Deserialize, Serialize};
use specta::Type;

/// A part of something that is known about a project, with words of a search.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct FoundKnowledgeDto {
    /// `memory`, `decision`, `document`, or `card`.
    pub source: String,
    /// An id, or the path of a document.
    pub place: String,
    /// Title of the part. Empty when it has none.
    pub heading: String,
    /// Of a memory.
    pub kind: Option<String>,
    /// The part.
    pub text: String,
}

impl From<FoundKnowledge> for FoundKnowledgeDto {
    fn from(value: FoundKnowledge) -> Self {
        let piece = value.hit.piece;
        Self {
            source: piece.source.as_str().to_owned(),
            place: piece.place,
            heading: piece.heading,
            kind: value.kind.map(|own| own.as_str().to_owned()),
            text: piece.text,
        }
    }
}

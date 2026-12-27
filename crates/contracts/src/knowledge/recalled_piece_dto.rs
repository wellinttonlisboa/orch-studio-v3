//! [`RecalledPieceDto`].

use domain::RecalledPiece;
use serde::{Deserialize, Serialize};
use specta::Type;

/// Something about the project that an agent was reminded of.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct RecalledPieceDto {
    /// `memory`, `decision`, or `document`.
    pub source: String,
    /// An id, or the path of a document.
    pub place: String,
    /// Title of the part. Empty when it has none.
    pub heading: String,
    /// Of a memory.
    pub kind: Option<String>,
    /// What the agent read.
    pub text: String,
}

impl From<RecalledPiece> for RecalledPieceDto {
    fn from(value: RecalledPiece) -> Self {
        Self {
            source: value.source.as_str().to_owned(),
            place: value.place,
            heading: value.heading,
            kind: value.kind.map(|own| own.as_str().to_owned()),
            text: value.text,
        }
    }
}

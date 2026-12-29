//! [`ConflictedFile`].

use super::merge_conflict::MergeConflict;
use super::text_piece::TextPiece;

/// A file that the project and the copy changed, and that does not come together by itself.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ConflictedFile {
    /// Its path from the root of the repository.
    pub path: String,
    /// What there is to decide.
    pub conflict: FileConflict,
}

/// What there is to decide in a file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FileConflict {
    /// Some of its lines.
    Lines(Vec<TextPiece>),
    /// Which of the two stays: it is not text, or one side deleted it.
    Whole {
        /// Told from what the sides have.
        id: String,
        /// Bytes in the project. None when it was deleted there.
        project: Option<u64>,
        /// Bytes in the copy. None when it was deleted there.
        conversation: Option<u64>,
    },
}

impl ConflictedFile {
    /// Conflicts in its lines.
    pub fn line_conflicts(&self) -> impl Iterator<Item = &MergeConflict> {
        let pieces = match &self.conflict {
            FileConflict::Lines(pieces) => pieces.as_slice(),
            FileConflict::Whole { .. } => &[],
        };
        pieces.iter().filter_map(|own| match own {
            TextPiece::Conflict(conflict) => Some(conflict),
            TextPiece::Settled(_) => None,
        })
    }

    /// Ids of what there is to decide.
    #[must_use]
    pub fn conflict_ids(&self) -> Vec<&str> {
        match &self.conflict {
            FileConflict::Whole { id, .. } => vec![id],
            FileConflict::Lines(_) => self.line_conflicts().map(|own| own.id.as_str()).collect(),
        }
    }
}

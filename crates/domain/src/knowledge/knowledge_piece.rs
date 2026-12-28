//! [`KnowledgePiece`] and [`KnowledgeHit`].

use super::KnowledgeSource;

/// A part of what is known, small enough to be read alone.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KnowledgePiece {
    /// What it is a part of.
    pub source: KnowledgeSource,
    /// Which one: an id, or the path of a document.
    pub place: String,
    /// Title of the part. Empty when it has none.
    pub heading: String,
    /// What it says.
    pub text: String,
}

/// A part that has words of a search.
#[derive(Debug, Clone, PartialEq)]
pub struct KnowledgeHit {
    /// The part.
    pub piece: KnowledgePiece,
    /// How many of the words it has.
    pub matched: usize,
    /// From 0 to 1: how much of what is rare in the search it has.
    pub relevance: f64,
    /// Whether it is about the same subject, by who reads subjects.
    pub same_subject: bool,
}

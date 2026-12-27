//! [`CountedAnswer`].

use domain::TokenCounts;

/// All that is taken of an answer of a model. There is no field for what was said.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct CountedAnswer {
    /// Tells it from every other one, in any file.
    pub(super) name: String,
    pub(super) at_unix_ms: i64,
    pub(super) model: Option<String>,
    pub(super) folder: Option<String>,
    pub(super) session: String,
    pub(super) session_began_at_unix_ms: i64,
    /// Whether a program started the session.
    pub(super) by_program: bool,
    pub(super) tokens: TokenCounts,
}

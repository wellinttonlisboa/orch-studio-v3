use serde::Deserialize;
use specta::Type;

/// The answer of the person about the history of the CLIs. A no erases what was read.
#[derive(Debug, Clone, Copy, Deserialize, Type)]
pub struct AnswerCliHistoryBody {
    /// Whether it may be read.
    pub allowed: bool,
}

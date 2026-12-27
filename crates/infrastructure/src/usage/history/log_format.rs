//! [`LogFormat`].

use chrono::DateTime;
use serde::{Deserialize, Serialize};

use super::counted_answer::CountedAnswer;

/// What the lines before say about the next ones. It is kept between two readings of a file.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub(super) struct LogState {
    pub(super) session: Option<String>,
    pub(super) began_at_unix_ms: Option<i64>,
    pub(super) folder: Option<String>,
    pub(super) model: Option<String>,
    pub(super) by_program: bool,
    /// Whether the file tells the tokens of each answer, and not only the sums.
    pub(super) tells_each_answer: bool,
}

/// How a CLI writes its sessions, a JSON object in each line.
pub(super) trait LogFormat: Send + Sync {
    /// Slug of the CLI.
    fn provider(&self) -> &'static str;

    /// The answer that a line tells, if it does.
    fn read(&self, line: &str, state: &mut LogState) -> Option<CountedAnswer>;
}

pub(super) fn unix_ms(timestamp: &str) -> Option<i64> {
    DateTime::parse_from_rfc3339(timestamp).ok().map(|own| own.timestamp_millis())
}

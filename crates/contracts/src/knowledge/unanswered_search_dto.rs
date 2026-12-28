//! [`UnansweredSearchDto`].

use application::knowledge::use_cases::UnansweredSearchView;
use serde::{Deserialize, Serialize};
use specta::Type;

use super::memory_origin_dto::MemoryOriginDto;

/// Something that agents looked for and the project does not say.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct UnansweredSearchDto {
    /// In the words of the agent.
    pub text: String,
    /// Who looked for it the last time.
    pub origin: MemoryOriginDto,
    /// How many times.
    pub times: u32,
    /// The last time (Unix ms).
    #[specta(type = f64)]
    pub last_at_unix_ms: i64,
}

/// A search to take off the list.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct ForgetUnansweredSearchDto {
    /// Its text.
    pub text: String,
}

impl From<UnansweredSearchView> for UnansweredSearchDto {
    fn from((own, title): UnansweredSearchView) -> Self {
        Self {
            origin: MemoryOriginDto::new(&own.owner, title),
            text: own.text,
            times: own.times,
            last_at_unix_ms: own.last_at_unix_ms,
        }
    }
}

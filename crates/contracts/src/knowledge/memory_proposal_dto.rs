//! [`MemoryProposalDto`].

use application::knowledge::use_cases::ProposalView;
use domain::MemoryId;
use serde::{Deserialize, Serialize};
use specta::Type;

use super::memory_origin_dto::MemoryOriginDto;

/// Something that an agent learned, and that waits for a person.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct MemoryProposalDto {
    /// Its id, and the one of the memory that it becomes.
    pub id: String,
    /// `decision`, `how_to`, `caution`, or `fact`.
    pub kind: String,
    /// What it says.
    pub text: String,
    /// Where the agent learned it.
    pub origin: MemoryOriginDto,
    /// The memory that it says the opposite of, while there is one.
    pub replaces: Option<ReplacedMemoryDto>,
    /// When the agent told (Unix ms).
    #[specta(type = f64)]
    pub created_at_unix_ms: i64,
}

/// A memory that a proposal says the opposite of.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct ReplacedMemoryDto {
    /// Which one.
    pub id: String,
    /// What it says now.
    pub text: String,
}

/// What a proposal says after a person changed it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct MemoryProposalInputDto {
    /// `decision`, `how_to`, `caution`, or `fact`.
    pub kind: String,
    /// What it says.
    pub text: String,
}

impl From<ProposalView> for MemoryProposalDto {
    fn from(value: ProposalView) -> Self {
        let own = value.proposal;
        let replaced = own.replaces().map(MemoryId::as_str).zip(value.replaced_text);
        Self {
            id: own.id().as_str().to_owned(),
            kind: own.kind().as_str().to_owned(),
            text: own.text().to_owned(),
            origin: MemoryOriginDto::new(own.origin(), value.origin_title),
            replaces: replaced.map(|(id, text)| ReplacedMemoryDto { id: id.to_owned(), text }),
            created_at_unix_ms: own.created_at_unix_ms(),
        }
    }
}

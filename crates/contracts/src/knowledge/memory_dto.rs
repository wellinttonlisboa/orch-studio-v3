//! Project memory transport contract.

use application::knowledge::use_cases::{MemoryView, NamedMemoryUse};
use domain::{AgentRunOwner, Memory};
use serde::{Deserialize, Serialize};
use specta::Type;

use super::memory_origin_dto::MemoryOriginDto;

/// Something that is good to know about a project.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct MemoryDto {
    /// Stable memory id.
    pub id: String,
    /// `team` or `person`.
    pub owner: String,
    /// `decision`, `how_to`, `caution`, or `fact`.
    pub kind: String,
    /// What it says.
    pub text: String,
    /// Where an agent learned it. None for one that a person wrote.
    pub origin: Option<MemoryOriginDto>,
    /// Created at (Unix ms).
    #[specta(type = f64)]
    pub created_at_unix_ms: i64,
    /// Last updated at (Unix ms).
    #[specta(type = f64)]
    pub updated_at_unix_ms: i64,
    /// How many times agents began with it.
    pub times: u32,
    /// The last places where they did.
    pub uses: Vec<MemoryUseDto>,
}

/// A place where a memory was of use.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct MemoryUseDto {
    /// `card` or `conversation`.
    pub owner_kind: String,
    /// Which one.
    pub owner_id: String,
    /// None when it is gone.
    pub title: Option<String>,
    /// The last time (Unix ms).
    #[specta(type = f64)]
    pub last_at_unix_ms: i64,
}

impl From<NamedMemoryUse> for MemoryUseDto {
    fn from(value: NamedMemoryUse) -> Self {
        let (owner_kind, owner_id) = match &value.owner {
            AgentRunOwner::Card(id) => ("card", id.as_str()),
            AgentRunOwner::Conversation(id) => ("conversation", id.as_str()),
        };
        Self {
            owner_kind: owner_kind.to_owned(),
            owner_id: owner_id.to_owned(),
            title: value.title,
            last_at_unix_ms: value.last_at_unix_ms,
        }
    }
}

/// One that was just written.
impl From<Memory> for MemoryDto {
    fn from(value: Memory) -> Self {
        Self {
            id: value.id().as_str().to_owned(),
            owner: value.owner().as_str().to_owned(),
            kind: value.kind().as_str().to_owned(),
            text: value.text().to_owned(),
            origin: value.origin().map(|own| MemoryOriginDto::new(own, None)),
            created_at_unix_ms: value.created_at_unix_ms(),
            updated_at_unix_ms: value.updated_at_unix_ms(),
            times: 0,
            uses: Vec::new(),
        }
    }
}

impl From<MemoryView> for MemoryDto {
    fn from(value: MemoryView) -> Self {
        let uses = value.uses.into_iter().map(Into::into).collect();
        let own = value.memory.origin();
        let origin = own.map(|own| MemoryOriginDto::new(own, value.origin_title));
        Self { origin, times: value.times, uses, ..value.memory.into() }
    }
}

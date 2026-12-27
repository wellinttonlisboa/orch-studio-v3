//! [`MemoryOriginDto`].

use domain::AgentRunOwner;
use serde::{Deserialize, Serialize};
use specta::Type;

/// The card or the conversation where an agent learned something.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct MemoryOriginDto {
    /// `card` or `conversation`.
    pub owner_kind: String,
    /// Which one.
    pub owner_id: String,
    /// None when it is gone, or is on the computer of someone else.
    pub title: Option<String>,
}

impl MemoryOriginDto {
    /// With the title that it has now.
    #[must_use]
    pub fn new(owner: &AgentRunOwner, title: Option<String>) -> Self {
        let (owner_kind, owner_id) = match owner {
            AgentRunOwner::Card(id) => ("card", id.as_str()),
            AgentRunOwner::Conversation(id) => ("conversation", id.as_str()),
        };
        Self { owner_kind: owner_kind.to_owned(), owner_id: owner_id.to_owned(), title }
    }
}

//! [`MemoryProposal`].

use super::memory::checked;
use super::{KnowledgeError, MemoryId, MemoryKind};
use crate::agent_run::AgentRunOwner;

/// Something that an agent learned, and that no other agent reads until a person keeps it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MemoryProposal {
    id: MemoryId,
    kind: MemoryKind,
    text: String,
    origin: AgentRunOwner,
    replaces: Option<MemoryId>,
    created_at_unix_ms: i64,
}

impl MemoryProposal {
    /// One that says something a memory may say. `replaces` is the memory that it says the opposite
    /// of.
    pub fn new(
        id: MemoryId,
        kind: MemoryKind,
        text: &str,
        origin: AgentRunOwner,
        replaces: Option<MemoryId>,
        created_at_unix_ms: i64,
    ) -> Result<Self, KnowledgeError> {
        Ok(Self { id, kind, text: checked(text)?, origin, replaces, created_at_unix_ms })
    }

    /// Changes what it says.
    pub fn correct(&mut self, kind: MemoryKind, text: &str) -> Result<(), KnowledgeError> {
        self.text = checked(text)?;
        self.kind = kind;
        Ok(())
    }

    /// Its id, and the one of the memory that it becomes.
    #[must_use]
    pub const fn id(&self) -> &MemoryId {
        &self.id
    }

    /// What kind of thing it says.
    #[must_use]
    pub const fn kind(&self) -> MemoryKind {
        self.kind
    }

    /// What it says.
    #[must_use]
    pub fn text(&self) -> &str {
        &self.text
    }

    /// Where the agent learned it.
    #[must_use]
    pub const fn origin(&self) -> &AgentRunOwner {
        &self.origin
    }

    /// The memory that is not true anymore if this one is.
    #[must_use]
    pub const fn replaces(&self) -> Option<&MemoryId> {
        self.replaces.as_ref()
    }

    /// When the agent told.
    #[must_use]
    pub const fn created_at_unix_ms(&self) -> i64 {
        self.created_at_unix_ms
    }
}

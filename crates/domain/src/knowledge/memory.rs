//! [`Memory`].

use crate::agent_run::AgentRunOwner;

use super::{KnowledgeError, MemoryId, MemoryKind, MemoryOwner, holds_credential};

const MAX_TEXT: usize = 4_000;

/// Something that is worth knowing before working on a project.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Memory {
    id: MemoryId,
    owner: MemoryOwner,
    kind: MemoryKind,
    text: String,
    origin: Option<AgentRunOwner>,
    created_at_unix_ms: i64,
    updated_at_unix_ms: i64,
}

pub(super) fn checked(text: &str) -> Result<String, KnowledgeError> {
    let text = text.trim();
    if text.is_empty() || text.chars().count() > MAX_TEXT {
        return Err(KnowledgeError::InvalidMemory);
    }
    // It goes to agents, and one of the team goes to the repository.
    if holds_credential(text) {
        return Err(KnowledgeError::HoldsCredential);
    }
    Ok(text.to_owned())
}

impl Memory {
    /// Writes one.
    pub fn new(
        id: MemoryId,
        owner: MemoryOwner,
        kind: MemoryKind,
        text: &str,
        now_unix_ms: i64,
    ) -> Result<Self, KnowledgeError> {
        let text = checked(text)?;
        let (created_at_unix_ms, updated_at_unix_ms) = (now_unix_ms, now_unix_ms);
        Ok(Self { id, owner, kind, text, origin: None, created_at_unix_ms, updated_at_unix_ms })
    }

    /// One that was kept.
    pub fn restore(
        id: MemoryId,
        owner: MemoryOwner,
        kind: MemoryKind,
        text: &str,
        (created_at_unix_ms, updated_at_unix_ms): (i64, i64),
    ) -> Result<Self, KnowledgeError> {
        let text = checked(text)?;
        Ok(Self { id, owner, kind, text, origin: None, created_at_unix_ms, updated_at_unix_ms })
    }

    /// Says where an agent learned it.
    #[must_use]
    pub fn learned_in(mut self, origin: Option<AgentRunOwner>) -> Self {
        self.origin = origin;
        self
    }

    /// Where an agent learned it. None for one that a person wrote.
    #[must_use]
    pub const fn origin(&self) -> Option<&AgentRunOwner> {
        self.origin.as_ref()
    }

    /// Changes what it says and who has it.
    pub fn correct(
        &mut self,
        owner: MemoryOwner,
        kind: MemoryKind,
        text: &str,
        now_unix_ms: i64,
    ) -> Result<(), KnowledgeError> {
        self.text = checked(text)?;
        (self.owner, self.kind, self.updated_at_unix_ms) = (owner, kind, now_unix_ms);
        Ok(())
    }

    /// Its id.
    #[must_use]
    pub const fn id(&self) -> &MemoryId {
        &self.id
    }

    /// Who has it.
    #[must_use]
    pub const fn owner(&self) -> MemoryOwner {
        self.owner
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

    /// When it was written.
    #[must_use]
    pub const fn created_at_unix_ms(&self) -> i64 {
        self.created_at_unix_ms
    }

    /// When it last changed.
    #[must_use]
    pub const fn updated_at_unix_ms(&self) -> i64 {
        self.updated_at_unix_ms
    }
}

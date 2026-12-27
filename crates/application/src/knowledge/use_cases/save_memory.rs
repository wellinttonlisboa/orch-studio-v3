//! [`SaveMemoryHandler`].

use domain::{Memory, MemoryId, MemoryKind, MemoryOwner, ProjectId};

use crate::knowledge::ports::MemoryRepository;
use crate::shared::ports::{Clock, PortError, domain_unix_ms};
use crate::shared::unique_entity_id::unique_entity_id;

/// A memory as a person wrote it.
#[derive(Debug, Clone)]
pub struct SaveMemoryQuery {
    /// Its project.
    pub project_id: String,
    /// The one to correct. None for a new one.
    pub id: Option<String>,
    /// `team` or `person`.
    pub owner: String,
    /// `decision`, `how_to`, `caution`, or `fact`.
    pub kind: String,
    /// What it says.
    pub text: String,
}

/// Writes or corrects a memory.
pub struct SaveMemoryHandler<'a> {
    memories: &'a dyn MemoryRepository,
    clock: &'a dyn Clock,
}

impl<'a> SaveMemoryHandler<'a> {
    /// Creates the handler.
    #[must_use]
    pub const fn new(memories: &'a dyn MemoryRepository, clock: &'a dyn Clock) -> Self {
        Self { memories, clock }
    }

    /// Runs the use case.
    pub async fn handle(&self, query: SaveMemoryQuery) -> Result<Memory, PortError> {
        let project_id = ProjectId::new(query.project_id).map_err(PortError::rejected)?;
        let owner = MemoryOwner::parse(&query.owner).map_err(PortError::rejected)?;
        let kind = MemoryKind::parse(&query.kind).map_err(PortError::rejected)?;
        let now = domain_unix_ms(self.clock)?;
        let memory = if let Some(id) = query.id {
            let all = self.memories.list(&project_id).await?;
            let own = all.into_iter().find(|own| own.id().as_str() == id);
            let mut own = own.ok_or_else(|| PortError::missing("knowledge.not_found", ""))?;
            own.correct(owner, kind, &query.text, now).map_err(PortError::rejected)?;
            own
        } else {
            let id = MemoryId::new(unique_entity_id("memory", now)).map_err(PortError::rejected)?;
            Memory::new(id, owner, kind, &query.text, now).map_err(PortError::rejected)?
        };
        self.memories.save(&project_id, &memory).await?;
        Ok(memory)
    }
}

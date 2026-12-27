//! [`ListMemoriesHandler`].

use std::collections::HashMap;

use domain::{AgentRunOwner, Memory, MemoryUse, ProjectId};

use crate::agent_session::ports::AgentSessionRepository;
use crate::board::ports::BoardRepository;
use crate::knowledge::ports::{MemoryRepository, MemoryUses};
use crate::shared::ports::PortError;

/// How many places a memory names. The others are only counted.
const NAMED_USES: usize = 3;

/// A place where a memory was of use.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NamedMemoryUse {
    /// The card or the conversation.
    pub owner: AgentRunOwner,
    /// Its title. None when it is gone.
    pub title: Option<String>,
    /// The last time.
    pub last_at_unix_ms: i64,
}

/// A memory and where it was of use.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MemoryView {
    /// The memory.
    pub memory: Memory,
    /// How many times agents began with it.
    pub times: u32,
    /// The last places.
    pub uses: Vec<NamedMemoryUse>,
}

/// Lists the memories of a project.
pub struct ListMemoriesHandler<'a> {
    memories: &'a dyn MemoryRepository,
    uses: &'a dyn MemoryUses,
    boards: &'a dyn BoardRepository,
    sessions: &'a dyn AgentSessionRepository,
}

impl<'a> ListMemoriesHandler<'a> {
    /// Creates the handler.
    #[must_use]
    pub const fn new(
        memories: &'a dyn MemoryRepository,
        uses: &'a dyn MemoryUses,
        boards: &'a dyn BoardRepository,
        sessions: &'a dyn AgentSessionRepository,
    ) -> Self {
        Self { memories, uses, boards, sessions }
    }

    /// Runs the use case.
    pub async fn handle(&self, project_id: String) -> Result<Vec<MemoryView>, PortError> {
        let project_id = ProjectId::new(project_id).map_err(PortError::rejected)?;
        let memories = self.memories.list(&project_id).await?;
        let uses = self.uses.list(&project_id).await?;
        let mut titles: HashMap<String, Option<String>> = HashMap::new();
        let mut views = Vec::with_capacity(memories.len());
        for memory in memories {
            let own: Vec<&MemoryUse> =
                uses.iter().filter(|own| own.memory_id == *memory.id()).collect();
            let mut named = Vec::new();
            for own in own.iter().take(NAMED_USES) {
                let key = own.owner.key();
                if !titles.contains_key(&key) {
                    let title = self.title_of(&project_id, &own.owner).await;
                    titles.insert(key.clone(), title);
                }
                named.push(NamedMemoryUse {
                    owner: own.owner.clone(),
                    title: titles.get(&key).cloned().flatten(),
                    last_at_unix_ms: own.last_at_unix_ms,
                });
            }
            let times = own.iter().map(|own| own.times).sum();
            views.push(MemoryView { memory, times, uses: named });
        }
        Ok(views)
    }

    async fn title_of(&self, project_id: &ProjectId, owner: &AgentRunOwner) -> Option<String> {
        match owner {
            AgentRunOwner::Card(id) => {
                let board = self.boards.load(project_id).await.ok()?;
                board.card(id).map(|own| own.title().to_owned())
            }
            AgentRunOwner::Conversation(id) => {
                let own = self.sessions.get(project_id, id).await.ok()??;
                Some(own.title().to_owned())
            }
        }
    }
}

//! [`OriginTitles`].

use std::collections::HashMap;

use domain::{AgentRunOwner, ProjectId};

use crate::agent_session::ports::AgentSessionRepository;
use crate::board::ports::BoardRepository;

/// Gives cards and conversations their titles. Each is only read once.
pub struct OriginTitles<'a> {
    boards: &'a dyn BoardRepository,
    sessions: &'a dyn AgentSessionRepository,
    known: HashMap<String, Option<String>>,
}

impl<'a> OriginTitles<'a> {
    /// Knows none yet.
    #[must_use]
    pub fn new(boards: &'a dyn BoardRepository, sessions: &'a dyn AgentSessionRepository) -> Self {
        Self { boards, sessions, known: HashMap::new() }
    }

    /// None for one that is gone, or that is only on the computer of someone else.
    pub async fn of(&mut self, project_id: &ProjectId, owner: &AgentRunOwner) -> Option<String> {
        let key = owner.key();
        if let Some(own) = self.known.get(&key) {
            return own.clone();
        }
        let own = self.read(project_id, owner).await;
        self.known.insert(key, own.clone());
        own
    }

    async fn read(&self, project_id: &ProjectId, owner: &AgentRunOwner) -> Option<String> {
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

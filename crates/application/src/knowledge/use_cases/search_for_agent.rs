//! [`SearchForAgentHandler`].

use domain::{AgentRunOwner, ProjectId, RecalledPiece, SearchWords, holds_credential};

use super::{FoundKnowledge, SearchKnowledgeHandler, SearchKnowledgeQuery};
use crate::knowledge::ports::UnansweredSearches;
use crate::knowledge::services::{Recall, matters};
use crate::project::ports::ProjectRepository;
use crate::shared::ports::{PortError, domain_unix_ms};

/// How many the index looks at to find the ones that matter.
const CANDIDATES: usize = 40;
/// More than this takes the place of the work in the memory of the agent.
const MOST_CHARS: usize = 10_000;

/// Searches what is known for an agent at work. It cannot pick from a list as a person does, so it
/// only gets what has to do with its question. What nobody wrote is kept, for a person to see.
pub struct SearchForAgentHandler<'a> {
    /// Registered projects.
    pub projects: &'a dyn ProjectRepository,
    /// What is known, and where each memory was of use.
    pub recall: Recall<'a>,
    /// What has no answer.
    pub unanswered: &'a dyn UnansweredSearches,
}

impl SearchForAgentHandler<'_> {
    /// Runs the use case.
    pub async fn handle(
        &self,
        query: SearchKnowledgeQuery,
        owner: &AgentRunOwner,
    ) -> Result<Vec<FoundKnowledge>, PortError> {
        let project_id = ProjectId::new(&*query.project_id).map_err(PortError::rejected)?;
        let (text, most) = (query.text.clone(), query.most);
        let words = SearchWords::of(&text).as_slice().len();
        let search = SearchKnowledgeHandler::new(self.projects, self.recall.base);
        let found = search.handle(SearchKnowledgeQuery { most: CANDIDATES, ..query }).await?;
        let mut room = MOST_CHARS;
        let mut own = Vec::new();
        for one in found.into_iter().filter(|own| matters(&own.hit, words)).take(most) {
            let size = one.hit.piece.text.chars().count();
            if size <= room {
                room -= size;
                own.push(one);
            }
        }
        // The agent has its answer, whatever happens to the counts.
        let _ = self.count(&project_id, owner, &text, &own).await;
        Ok(own)
    }

    async fn count(
        &self,
        project_id: &ProjectId,
        owner: &AgentRunOwner,
        text: &str,
        found: &[FoundKnowledge],
    ) -> Result<(), PortError> {
        if !found.is_empty() {
            let pieces: Vec<_> = found.iter().cloned().map(RecalledPiece::from).collect();
            self.recall.used(project_id, owner, &pieces).await;
            return self.unanswered.forget(project_id, text).await;
        }
        if text.trim().is_empty() || holds_credential(text) {
            return Ok(());
        }
        let now = domain_unix_ms(self.recall.clock)?;
        self.unanswered.add(project_id, owner, text, now).await
    }
}

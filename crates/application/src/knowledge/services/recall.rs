//! [`Recall`].

use domain::{
    AgentRunOwner, KnowledgeHit, KnowledgeSource, MemoryId, Project, ProjectId, RecalledPiece,
    SearchWords,
};

use super::KnowledgeBase;
use crate::knowledge::ports::{MemoryChoicesRepository, MemoryUses};
use crate::shared::ports::{Clock, PortError, domain_unix_ms};

/// More than this takes the place of the work in the memory of the agent.
const MOST_PIECES: usize = 6;
const MOST_CHARS: usize = 8_000;
/// How many the index looks at to find them.
const CANDIDATES: usize = 40;
/// How much a piece about the same subject has to stand out. An agent does not choose what it is
/// reminded of.
const DEVIATIONS: f32 = 2.0;
/// One common word in both says nothing.
const FEWEST_WORDS: usize = 2;
/// How much of what is rare in the request a piece needs.
const LOWEST_RELEVANCE: f64 = 0.3;

/// Reminds agents of what is known about a project, when it has to do with what they are asked.
#[derive(Clone, Copy)]
pub struct Recall<'a> {
    /// What is known.
    pub base: KnowledgeBase<'a>,
    /// Whether the person wants it.
    pub choices: &'a dyn MemoryChoicesRepository,
    /// Where each memory was of use.
    pub uses: &'a dyn MemoryUses,
    /// The moment of now.
    pub clock: &'a dyn Clock,
}

/// Whether a piece has to do with a request of so many words.
pub(in crate::knowledge) fn matters(hit: &KnowledgeHit, words: usize) -> bool {
    let by_words = hit.matched >= FEWEST_WORDS.min(words) && hit.relevance >= LOWEST_RELEVANCE;
    by_words || hit.same_subject
}

impl Recall<'_> {
    /// What has to do with a request, and the agent was not reminded of yet. Work goes on without
    /// it when something fails here, so there is no error.
    pub async fn about(
        &self,
        project: &Project,
        request: &str,
        known: &[RecalledPiece],
    ) -> Vec<RecalledPiece> {
        self.find(project, request, known).await.unwrap_or_default()
    }

    async fn find(
        &self,
        project: &Project,
        request: &str,
        known: &[RecalledPiece],
    ) -> Result<Vec<RecalledPiece>, PortError> {
        let own = self.choices.load(Some(project.id())).await?;
        if !own.over(self.choices.load(None).await?).remembers() {
            return Ok(Vec::new());
        }
        let words = SearchWords::of(request);
        let found = self.base.search(project, request, (CANDIDATES, DEVIATIONS)).await?;
        let mut pieces: Vec<RecalledPiece> = Vec::new();
        let mut room = MOST_CHARS;
        for hit in found.hits.into_iter().filter(|hit| matters(hit, words.as_slice().len())) {
            let piece = hit.piece;
            let same = |own: &RecalledPiece| {
                own.source == piece.source && own.place == piece.place && own.text == piece.text
            };
            let size = piece.text.chars().count();
            if known.iter().any(same) || size > room {
                continue;
            }
            room -= size;
            let is_memory = piece.source == KnowledgeSource::Memory;
            let memory =
                found.memories.iter().find(|own| is_memory && own.id().as_str() == piece.place);
            pieces.push(RecalledPiece {
                source: piece.source,
                kind: memory.map(domain::Memory::kind),
                place: piece.place,
                heading: piece.heading,
                text: piece.text,
            });
            if pieces.len() == MOST_PIECES {
                break;
            }
        }
        Ok(pieces)
    }

    /// Counts that an agent began with these.
    pub async fn used(
        &self,
        project_id: &ProjectId,
        owner: &AgentRunOwner,
        pieces: &[RecalledPiece],
    ) {
        let memories = pieces.iter().filter(|own| own.source == KnowledgeSource::Memory);
        let ids: Vec<_> = memories.filter_map(|own| MemoryId::new(&*own.place).ok()).collect();
        if let Ok(now) = domain_unix_ms(self.clock)
            && !ids.is_empty()
        {
            // The agent already works; a count that is missing does not stop it.
            let _ = self.uses.add(project_id, owner, &ids, now).await;
        }
    }
}

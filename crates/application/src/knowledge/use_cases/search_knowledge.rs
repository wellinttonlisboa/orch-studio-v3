//! [`SearchKnowledgeHandler`].

use domain::{KnowledgeHit, KnowledgePiece, MemoryKind, ProjectId, RecalledPiece};

use crate::knowledge::services::KnowledgeBase;
use crate::project::ports::ProjectRepository;
use crate::shared::ports::PortError;

/// Who searches picks from the list, so it may have less certain ones.
const DEVIATIONS: f32 = 1.0;

/// What to look for.
#[derive(Debug, Clone)]
pub struct SearchKnowledgeQuery {
    /// Where.
    pub project_id: String,
    /// In the words of the person.
    pub text: String,
    /// How many at most.
    pub most: usize,
}

/// Something that was found.
#[derive(Debug, Clone, PartialEq)]
pub struct FoundKnowledge {
    /// The part with the words.
    pub hit: KnowledgeHit,
    /// Of a memory.
    pub kind: Option<MemoryKind>,
}

impl From<FoundKnowledge> for RecalledPiece {
    fn from(FoundKnowledge { hit, kind }: FoundKnowledge) -> Self {
        let KnowledgePiece { source, place, heading, text } = hit.piece;
        Self { source, place, heading, kind, text }
    }
}

/// Looks for words in everything that is known about a project.
pub struct SearchKnowledgeHandler<'a> {
    projects: &'a dyn ProjectRepository,
    base: KnowledgeBase<'a>,
}

impl<'a> SearchKnowledgeHandler<'a> {
    /// Creates the handler.
    #[must_use]
    pub const fn new(projects: &'a dyn ProjectRepository, base: KnowledgeBase<'a>) -> Self {
        Self { projects, base }
    }

    /// Runs the use case.
    pub async fn handle(
        &self,
        query: SearchKnowledgeQuery,
    ) -> Result<Vec<FoundKnowledge>, PortError> {
        let project_id = ProjectId::new(query.project_id).map_err(PortError::rejected)?;
        let project = self.projects.find_by_id(&project_id).await?;
        let project = project.ok_or_else(|| PortError::missing("project.not_found", ""))?;
        let found = self.base.search(&project, &query.text, (query.most, DEVIATIONS)).await?;
        let kind_of = |hit: &KnowledgeHit| {
            let place = &hit.piece.place;
            let own = found.memories.iter().find(|own| own.id().as_str() == place);
            own.map(domain::Memory::kind)
        };
        Ok(found
            .hits
            .iter()
            .map(|hit| FoundKnowledge { kind: kind_of(hit), hit: hit.clone() })
            .collect())
    }
}

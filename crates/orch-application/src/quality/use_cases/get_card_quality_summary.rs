//! Get card quality summary use case.

use crate::project::ports::ProjectRepository;
use crate::quality::ports::SessionMetricRepository;
use crate::quality::summarize_metrics::card_summary;
use crate::shared::ports::PortError;
use orch_domain::{CardId, CardQualitySummary, ProjectId};

/// Aggregates session metrics for a single card.
pub struct GetCardQualitySummaryQuery {
    /// Registered project id.
    pub project_id: String,
    /// Board card id.
    pub card_id: String,
}

/// Card roll-up.
pub struct GetCardQualitySummaryOutput {
    /// Summary aggregate.
    pub summary: CardQualitySummary,
}

/// Builds a card-scoped quality summary.
pub struct GetCardQualitySummaryHandler<'a> {
    projects: &'a dyn ProjectRepository,
    repo: &'a dyn SessionMetricRepository,
}

impl<'a> GetCardQualitySummaryHandler<'a> {
    /// Creates the handler.
    pub const fn new(
        projects: &'a dyn ProjectRepository,
        repo: &'a dyn SessionMetricRepository,
    ) -> Self {
        Self { projects, repo }
    }

    /// Aggregates metrics for the card.
    pub async fn handle(
        &self,
        query: GetCardQualitySummaryQuery,
    ) -> Result<GetCardQualitySummaryOutput, PortError> {
        let project_id =
            ProjectId::new(query.project_id).map_err(|e| PortError::Validation(e.to_string()))?;
        let card_id =
            CardId::new(query.card_id).map_err(|e| PortError::Validation(e.to_string()))?;
        if self.projects.find_by_id(&project_id).await?.is_none() {
            return Err(PortError::Validation("project not found".into()));
        }
        let items = self.repo.list(&project_id).await?;
        let filtered: Vec<_> =
            items.into_iter().filter(|row| row.card_id() == Some(&card_id)).collect();
        let summary = card_summary(card_id.as_str(), &filtered);
        Ok(GetCardQualitySummaryOutput { summary })
    }
}

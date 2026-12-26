//! Record session metric use case.

use crate::project::ports::ProjectRepository;
use crate::quality::ports::SessionMetricRepository;
use crate::shared::ports::{Clock, PortError};
use crate::shared::unique_entity_id::unique_entity_id;
use orch_domain::{
    CardId, MetricGateVerdict, ProjectId, SessionMetricDraft, SessionMetricId, SessionMetricRecord,
};

/// Appends one session economics row.
pub struct RecordSessionMetricQuery {
    /// Registered project id.
    pub project_id: String,
    /// Optional card id.
    pub card_id: Option<String>,
    /// Agent kind slug.
    pub agent_kind_slug: String,
    /// Input tokens.
    pub input_tokens: u64,
    /// Output tokens.
    pub output_tokens: u64,
    /// Cache read tokens.
    pub cache_read_tokens: u64,
    /// Estimated USD cost.
    pub cost_usd: f64,
    /// Gate verdict token.
    pub gate_verdict: String,
    /// Wall duration in milliseconds.
    pub duration_ms: u64,
}

/// Record result.
pub struct RecordSessionMetricOutput {
    /// Persisted metric row.
    pub item: SessionMetricRecord,
}

/// Appends a session economics metric.
pub struct RecordSessionMetricHandler<'a> {
    projects: &'a dyn ProjectRepository,
    repo: &'a dyn SessionMetricRepository,
    clock: &'a dyn Clock,
}

impl<'a> RecordSessionMetricHandler<'a> {
    /// Creates the handler.
    pub const fn new(
        projects: &'a dyn ProjectRepository,
        repo: &'a dyn SessionMetricRepository,
        clock: &'a dyn Clock,
    ) -> Self {
        Self { projects, repo, clock }
    }

    /// Validates and appends a metric row.
    pub async fn handle(
        &self,
        query: RecordSessionMetricQuery,
    ) -> Result<RecordSessionMetricOutput, PortError> {
        let project_id =
            ProjectId::new(query.project_id).map_err(|e| PortError::Validation(e.to_string()))?;
        if self.projects.find_by_id(&project_id).await?.is_none() {
            return Err(PortError::NotFound("project not found".into()));
        }
        let card_id = match query.card_id {
            None => None,
            Some(raw) if raw.trim().is_empty() => None,
            Some(raw) => Some(CardId::new(raw).map_err(|e| PortError::Validation(e.to_string()))?),
        };
        let gate_verdict = MetricGateVerdict::from_str_token(&query.gate_verdict)
            .map_err(|e| PortError::Validation(e.to_string()))?;
        let millis = self.clock.unix_millis();
        let recorded_at_unix_ms = i64::try_from(millis)
            .map_err(|_| PortError::Validation("clock out of range".into()))?;
        let id = SessionMetricId::new(unique_entity_id("m", recorded_at_unix_ms))
            .map_err(|e| PortError::Validation(e.to_string()))?;
        let draft = SessionMetricDraft {
            id,
            card_id,
            agent_kind_slug: query.agent_kind_slug,
            input_tokens: query.input_tokens,
            output_tokens: query.output_tokens,
            cache_read_tokens: query.cache_read_tokens,
            cost_usd: query.cost_usd,
            gate_verdict,
            duration_ms: query.duration_ms,
            recorded_at_unix_ms,
        };
        let item = SessionMetricRecord::from_draft(draft)
            .map_err(|e| PortError::Validation(e.to_string()))?;
        self.repo.append(&project_id, &item).await?;
        Ok(RecordSessionMetricOutput { item })
    }
}

#[cfg(test)]
#[path = "record_session_metric_test.rs"]
mod handler_test;

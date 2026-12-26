//! [`SqliteSessionMetricRepository`].

use orch_application::quality::ports::SessionMetricRepository;
use orch_application::shared::ports::PortError;
use orch_domain::{
    CardId, MetricGateVerdict, ProjectId, SessionMetricDraft, SessionMetricId, SessionMetricRecord,
};

use super::stored_session_metric::StoredSessionMetric;
use crate::shared::database::{Database, Records};

/// Cost and result of the agent runs of each project.
pub struct SqliteSessionMetricRepository {
    metrics: Records<StoredSessionMetric>,
}

impl SqliteSessionMetricRepository {
    /// Works on the database of this machine.
    #[must_use]
    pub const fn new(database: Database) -> Self {
        Self { metrics: Records::new(database, "session_metric") }
    }

    fn from_row(row: StoredSessionMetric) -> Result<SessionMetricRecord, PortError> {
        let id = SessionMetricId::new(row.id).map_err(|e| PortError::Repository(e.to_string()))?;
        let card_id = match row.card_id {
            None => None,
            Some(raw) if raw.trim().is_empty() => None,
            Some(raw) => Some(CardId::new(raw).map_err(|e| PortError::Repository(e.to_string()))?),
        };
        let gate_verdict = MetricGateVerdict::from_str_token(&row.gate_verdict)
            .map_err(|e| PortError::Repository(e.to_string()))?;
        let draft = SessionMetricDraft {
            id,
            card_id,
            agent_kind_slug: row.agent_kind_slug,
            input_tokens: row.input_tokens,
            output_tokens: row.output_tokens,
            cache_read_tokens: row.cache_read_tokens,
            cost_usd: row.cost_usd,
            gate_verdict,
            duration_ms: row.duration_ms,
            recorded_at_unix_ms: row.recorded_at_unix_ms,
        };
        SessionMetricRecord::from_draft(draft).map_err(|e| PortError::Repository(e.to_string()))
    }

    fn to_row(record: &SessionMetricRecord) -> StoredSessionMetric {
        StoredSessionMetric {
            id: record.id().as_str().to_owned(),
            card_id: record.card_id().map(|c| c.as_str().to_owned()),
            agent_kind_slug: record.agent_kind_slug().to_owned(),
            input_tokens: record.input_tokens(),
            output_tokens: record.output_tokens(),
            cache_read_tokens: record.cache_read_tokens(),
            cost_usd: record.cost_usd(),
            gate_verdict: record.gate_verdict().as_str().to_owned(),
            duration_ms: record.duration_ms(),
            recorded_at_unix_ms: record.recorded_at_unix_ms(),
        }
    }
}

#[async_trait::async_trait]
impl SessionMetricRepository for SqliteSessionMetricRepository {
    async fn append(
        &self,
        project_id: &ProjectId,
        record: &SessionMetricRecord,
    ) -> Result<(), PortError> {
        self.metrics.save(project_id.as_str(), record.id().as_str(), &Self::to_row(record)).await
    }

    async fn list(&self, project_id: &ProjectId) -> Result<Vec<SessionMetricRecord>, PortError> {
        let rows = self.metrics.all(project_id.as_str()).await?;
        Ok(rows.into_iter().filter_map(|row| Self::from_row(row).ok()).collect())
    }
}

//! File-backed [`SessionMetricRepository`].

use std::path::{Path, PathBuf};
use std::sync::Arc;

use orch_application::project::ports::ProjectRepository;
use orch_application::quality::ports::SessionMetricRepository;
use orch_application::shared::ports::PortError;
use orch_domain::{
    CardId, MetricGateVerdict, ProjectId, SessionMetricDraft, SessionMetricId, SessionMetricRecord,
};

use super::quality_file_schema::StoredSessionMetric;
use crate::shared::safe_project_path::{atomic_write, resolve_safe_relative_path};

const RELATIVE_METRICS: &str = ".orch-v3/quality/metrics.jsonl";

/// JSONL metrics store under `.orch-v3/quality/metrics.jsonl`.
pub struct FileSessionMetricRepository {
    projects: Arc<dyn ProjectRepository>,
}

impl FileSessionMetricRepository {
    /// Creates the repository.
    #[must_use]
    pub fn new(projects: Arc<dyn ProjectRepository>) -> Self {
        Self { projects }
    }

    async fn resolve_metrics_path(&self, project_id: &ProjectId) -> Result<PathBuf, PortError> {
        let project = self
            .projects
            .find_by_id(project_id)
            .await?
            .ok_or_else(|| PortError::Repository("project not found".into()))?;
        resolve_safe_relative_path(Path::new(project.path().as_str()), RELATIVE_METRICS)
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

    async fn read_all(&self, path: &Path) -> Result<Vec<SessionMetricRecord>, PortError> {
        if !path.exists() {
            return Ok(vec![]);
        }
        let bytes = tokio::fs::read(path)
            .await
            .map_err(|e| PortError::Repository(format!("read {}: {e}", path.display())))?;
        if bytes.is_empty() {
            return Ok(vec![]);
        }
        let text = String::from_utf8(bytes)
            .map_err(|e| PortError::Repository(format!("utf8 metrics: {e}")))?;
        let mut out = Vec::new();
        for line in text.lines() {
            if line.trim().is_empty() {
                continue;
            }
            let row: StoredSessionMetric = serde_json::from_str(line)
                .map_err(|e| PortError::Repository(format!("parse metrics line: {e}")))?;
            out.push(Self::from_row(row)?);
        }
        Ok(out)
    }
}

#[async_trait::async_trait]
impl SessionMetricRepository for FileSessionMetricRepository {
    async fn append(
        &self,
        project_id: &ProjectId,
        record: &SessionMetricRecord,
    ) -> Result<(), PortError> {
        let path = self.resolve_metrics_path(project_id).await?;
        let mut items = self.read_all(&path).await?;
        items.push(record.clone());
        let mut lines = String::new();
        for item in &items {
            let row = Self::to_row(item);
            let line = serde_json::to_string(&row)
                .map_err(|e| PortError::Repository(format!("encode metric: {e}")))?;
            lines.push_str(&line);
            lines.push('\n');
        }
        atomic_write(&path, lines.as_bytes()).await
    }

    async fn list(&self, project_id: &ProjectId) -> Result<Vec<SessionMetricRecord>, PortError> {
        let path = self.resolve_metrics_path(project_id).await?;
        self.read_all(&path).await
    }
}

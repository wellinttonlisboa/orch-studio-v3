//! File-backed [`SpecChecksStore`].

use std::sync::Arc;

use application::board::ports::{CardArtifactStore, SpecChecksStore};
use application::shared::ports::PortError;
use domain::{Card, ProjectId, SpecChecks};

use super::spec_checks_file_schema::StoredSpecChecks;

const CHECKS_JSON: &str = "checks.json";

/// Keeps the checks in the folder of the card, where the team sees them.
pub struct FsSpecChecksStore {
    artifacts: Arc<dyn CardArtifactStore>,
}

impl FsSpecChecksStore {
    #[must_use]
    pub fn new(artifacts: Arc<dyn CardArtifactStore>) -> Self {
        Self { artifacts }
    }
}

#[async_trait::async_trait]
impl SpecChecksStore for FsSpecChecksStore {
    async fn load(&self, project_id: &ProjectId, card: &Card) -> Result<SpecChecks, PortError> {
        let raw = self.artifacts.read(project_id, card, CHECKS_JSON).await?;
        if raw.trim().is_empty() {
            return Ok(SpecChecks::default());
        }
        let stored: StoredSpecChecks = serde_json::from_str(&raw)
            .map_err(|e| PortError::Repository(format!("checks json: {e}")))?;
        Ok(stored.into())
    }

    async fn save(
        &self,
        project_id: &ProjectId,
        card: &Card,
        checks: &SpecChecks,
    ) -> Result<(), PortError> {
        let json = serde_json::to_string_pretty(&StoredSpecChecks::from(checks))
            .map_err(|e| PortError::Repository(format!("encode checks: {e}")))?;
        self.artifacts.write(project_id, card, CHECKS_JSON, &json).await
    }
}

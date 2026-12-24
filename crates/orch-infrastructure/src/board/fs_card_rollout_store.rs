//! File-backed [`CardRolloutStore`].

use std::sync::Arc;

use orch_application::board::ports::{CardArtifactStore, CardRolloutStore};
use orch_application::shared::ports::PortError;
use orch_domain::{Card, CardRolloutRecord, ProjectId};

use super::card_rollout_markdown::{render_postmortem_markdown, render_release_markdown};
use super::rollout_file_schema::StoredRolloutRecord;

const ROLLOUT_JSON: &str = "rollout.json";

pub struct FsCardRolloutStore {
    artifacts: Arc<dyn CardArtifactStore>,
}

impl FsCardRolloutStore {
    #[must_use]
    pub fn new(artifacts: Arc<dyn CardArtifactStore>) -> Self {
        Self { artifacts }
    }

    async fn read_spec(&self, project_id: &ProjectId, card: &Card) -> Option<String> {
        match self.artifacts.read(project_id, card, "spec.md").await {
            Ok(body) if !body.trim().is_empty() => Some(body),
            _ => None,
        }
    }
}

#[async_trait::async_trait]
impl CardRolloutStore for FsCardRolloutStore {
    async fn load(
        &self,
        project_id: &ProjectId,
        card: &Card,
        spec_md: Option<&str>,
    ) -> Result<CardRolloutRecord, PortError> {
        let spec = match spec_md {
            Some(body) => Some(body.to_owned()),
            None => self.read_spec(project_id, card).await,
        };
        let bootstrap_spec = spec.as_deref();
        match self.artifacts.read(project_id, card, ROLLOUT_JSON).await {
            Ok(raw) => {
                let stored: StoredRolloutRecord = serde_json::from_str(&raw)
                    .map_err(|e| PortError::Repository(format!("rollout json: {e}")))?;
                stored.into_domain(card.id()).map_err(PortError::Repository)
            }
            Err(PortError::Io(msg))
                if msg.contains("os error 2") || msg.contains("No such file") =>
            {
                Ok(CardRolloutRecord::bootstrap(card.id().clone(), bootstrap_spec))
            }
            Err(other) => Err(other),
        }
    }

    async fn save(
        &self,
        project_id: &ProjectId,
        card: &Card,
        record: &CardRolloutRecord,
    ) -> Result<(), PortError> {
        let stored = StoredRolloutRecord::from_domain(record);
        let json = serde_json::to_string_pretty(&stored)
            .map_err(|e| PortError::Repository(format!("encode rollout: {e}")))?;
        self.artifacts.write(project_id, card, ROLLOUT_JSON, &json).await
    }

    async fn release_markdown_present(
        &self,
        project_id: &ProjectId,
        card: &Card,
    ) -> Result<bool, PortError> {
        markdown_nonempty(self.artifacts.read(project_id, card, "release.md").await)
    }

    async fn postmortem_markdown_present(
        &self,
        project_id: &ProjectId,
        card: &Card,
    ) -> Result<bool, PortError> {
        markdown_nonempty(self.artifacts.read(project_id, card, "postmortem.md").await)
    }

    async fn write_release_artifacts(
        &self,
        project_id: &ProjectId,
        card: &Card,
        record: &CardRolloutRecord,
        postmortem_summary: Option<&str>,
    ) -> Result<(), PortError> {
        let release = render_release_markdown(card, record);
        self.artifacts.write(project_id, card, "release.md", &release).await?;
        if record.postmortem_generated()
            && let Some(summary) = postmortem_summary
        {
            let body = render_postmortem_markdown(card, record, summary);
            self.artifacts.write(project_id, card, "postmortem.md", &body).await?;
        }
        Ok(())
    }
}

fn markdown_nonempty(result: Result<String, PortError>) -> Result<bool, PortError> {
    match result {
        Ok(body) => Ok(!body.trim().is_empty()),
        Err(PortError::Io(msg)) if msg.contains("os error 2") || msg.contains("No such file") => {
            Ok(false)
        }
        Err(other) => Err(other),
    }
}

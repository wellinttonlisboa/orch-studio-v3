//! File-backed [`CardReviewReportStore`].

use std::sync::Arc;

use orch_application::board::ports::{CardArtifactStore, CardReviewReportStore};
use orch_application::shared::ports::PortError;
use orch_domain::{Card, CardReviewReport, ProjectId};

use super::card_review_markdown::render_review_markdown;
use super::review_report_file_schema::StoredReviewReport;

const REPORT_JSON: &str = "review-report.json";

pub struct FsCardReviewReportStore {
    artifacts: Arc<dyn CardArtifactStore>,
}

impl FsCardReviewReportStore {
    #[must_use]
    pub fn new(artifacts: Arc<dyn CardArtifactStore>) -> Self {
        Self { artifacts }
    }
}

#[async_trait::async_trait]
impl CardReviewReportStore for FsCardReviewReportStore {
    async fn load(
        &self,
        project_id: &ProjectId,
        card: &Card,
    ) -> Result<CardReviewReport, PortError> {
        match self.artifacts.read(project_id, card, REPORT_JSON).await {
            Ok(raw) => {
                let stored: StoredReviewReport = serde_json::from_str(&raw)
                    .map_err(|e| PortError::Repository(format!("review json: {e}")))?;
                stored.into_domain().map_err(PortError::Repository)
            }
            Err(PortError::Io(msg))
                if msg.contains("os error 2") || msg.contains("No such file") =>
            {
                Ok(CardReviewReport::empty())
            }
            Err(other) => Err(other),
        }
    }

    async fn save(
        &self,
        project_id: &ProjectId,
        card: &Card,
        report: &CardReviewReport,
    ) -> Result<(), PortError> {
        let stored = StoredReviewReport::from_domain(report);
        let json = serde_json::to_string_pretty(&stored)
            .map_err(|e| PortError::Repository(format!("encode review: {e}")))?;
        self.artifacts.write(project_id, card, REPORT_JSON, &json).await?;
        let markdown = render_review_markdown(report);
        self.artifacts.write(project_id, card, "review.md", &markdown).await?;
        Ok(())
    }
}

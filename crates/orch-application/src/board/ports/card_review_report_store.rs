//! Outbound port for persisted guided review reports.

use async_trait::async_trait;
use orch_domain::{Card, CardReviewReport, ProjectId};

use crate::shared::ports::PortError;

/// Loads and saves structured review reports for a card.
#[async_trait]
pub trait CardReviewReportStore: Send + Sync {
    /// Returns the stored report or an empty default when missing.
    async fn load(
        &self,
        project_id: &ProjectId,
        card: &Card,
    ) -> Result<CardReviewReport, PortError>;

    /// Persists the report and regenerates `review.md`.
    async fn save(
        &self,
        project_id: &ProjectId,
        card: &Card,
        report: &CardReviewReport,
    ) -> Result<(), PortError>;
}

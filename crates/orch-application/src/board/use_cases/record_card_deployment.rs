//! Record homolog or production deployment.

use crate::board::ports::{BoardRepository, CardRolloutStore};
use crate::board::use_cases::record_card_deployment_params::RecordCardDeploymentParams;
use crate::shared::ports::{Clock, PortError};
use orch_domain::{CardId, CardRolloutRecord, DeploymentStatus, ProjectId, RolloutDeploymentPatch};

/// Records or updates a homolog or production deployment.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RecordCardDeploymentQuery {
    /// Owning project id.
    pub project_id: String,
    /// Card id.
    pub card_id: String,
    /// `homolog` or `production`.
    pub environment: String,
    /// Deployed version label.
    pub version: String,
    /// Feature flag key or label.
    pub feature_flag: String,
    /// Rollout percentage (`0`–`100`).
    pub rollout_percentage: u8,
    /// Optional CI pipeline URL.
    pub pipeline_url: Option<String>,
    /// Deployment status token.
    pub status: String,
    /// Operator notes.
    pub notes: String,
}

/// Updated rollout record after persisting a deployment.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RecordCardDeploymentOutput {
    /// Saved rollout aggregate.
    pub record: CardRolloutRecord,
}

pub struct RecordCardDeploymentHandler<'a> {
    boards: &'a dyn BoardRepository,
    rollouts: &'a dyn CardRolloutStore,
    clock: &'a dyn Clock,
}

impl<'a> RecordCardDeploymentHandler<'a> {
    #[must_use]
    pub const fn new(
        boards: &'a dyn BoardRepository,
        rollouts: &'a dyn CardRolloutStore,
        clock: &'a dyn Clock,
    ) -> Self {
        Self { boards, rollouts, clock }
    }

    pub async fn handle(
        &self,
        query: RecordCardDeploymentQuery,
    ) -> Result<RecordCardDeploymentOutput, PortError> {
        let project_id =
            ProjectId::new(query.project_id).map_err(|e| PortError::Validation(e.to_string()))?;
        let card_id =
            CardId::new(query.card_id).map_err(|e| PortError::Validation(e.to_string()))?;
        let params = RecordCardDeploymentParams::parse(
            &query.environment,
            query.version,
            query.feature_flag,
            query.rollout_percentage,
            query.pipeline_url,
            &query.status,
            query.notes,
        )
        .map_err(|e| PortError::Validation(e.to_string()))?;
        let board = self.boards.load(&project_id).await?;
        let card = board
            .card(&card_id)
            .ok_or_else(|| PortError::Validation("card not found".to_owned()))?;
        let mut record = self.rollouts.load(&project_id, card, None).await?;
        let mut deployment = params.into_deployment();
        if matches!(deployment.status(), DeploymentStatus::Deployed | DeploymentStatus::Verified) {
            deployment.apply_patch(RolloutDeploymentPatch::new(
                deployment.version().to_owned(),
                deployment.feature_flag().to_owned(),
                deployment.rollout_percentage(),
                deployment.pipeline_url().cloned(),
                deployment.status(),
                Some(self.clock.now_rfc3339()),
                deployment.notes().to_owned(),
            ));
        }
        record.record_deployment(deployment);
        self.rollouts.save(&project_id, card, &record).await?;
        Ok(RecordCardDeploymentOutput { record })
    }
}

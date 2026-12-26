//! [`RecordCardDeploymentHandler`].

use orch_domain::{
    CardId, CardPhase, DeploymentStatus, ProjectId, RolloutDeploymentPatch, RolloutEnvironment,
};

use super::output::RecordCardDeploymentOutput;
use super::query::RecordCardDeploymentQuery;
use crate::board::ports::{BoardRepository, CardRolloutStore};
use crate::board::use_cases::record_card_deployment_params::RecordCardDeploymentParams;
use crate::shared::ports::{Clock, PortError};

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
        let mut edit = self.boards.edit(&project_id).await?;
        let card = edit
            .board_mut()
            .card_mut(&card_id)
            .ok_or_else(|| PortError::Validation("card not found".to_owned()))?;
        let mut record = self.rollouts.load(&project_id, card, None).await?;
        let environment = params.environment();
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
        if environment == RolloutEnvironment::Production
            && !card.flow_track().is_phase_active(CardPhase::Homolog)
            && card.phase() != CardPhase::Production
        {
            card.set_phase(CardPhase::Production)
                .map_err(|e| PortError::Validation(e.to_string()))?;
        }
        self.rollouts.save(&project_id, card, &record).await?;
        edit.save().await?;
        Ok(RecordCardDeploymentOutput { record })
    }
}

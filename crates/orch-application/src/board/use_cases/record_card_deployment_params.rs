//! [`RecordCardDeploymentParams`] — validated deployment payload.

use orch_domain::board::BoardError;
use orch_domain::{
    DeploymentStatus, RolloutDeployment, RolloutDeploymentPatch, RolloutEnvironment,
    RolloutPercentage, RolloutPipelineUrl,
};

/// Validated fields for recording an environment deployment.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RecordCardDeploymentParams {
    environment: RolloutEnvironment,
    version: String,
    feature_flag: String,
    rollout_percentage: RolloutPercentage,
    pipeline_url: Option<RolloutPipelineUrl>,
    status: DeploymentStatus,
    notes: String,
}

impl RecordCardDeploymentParams {
    /// Parses wire tokens into domain deployment fields.
    pub fn parse(
        environment: &str,
        version: String,
        feature_flag: String,
        rollout_percentage: u8,
        pipeline_url: Option<String>,
        status: &str,
        notes: String,
    ) -> Result<Self, BoardError> {
        let environment = RolloutEnvironment::from_str_token(environment).ok_or_else(|| {
            BoardError::RolloutPromotionBlocked(format!("invalid environment: {environment}"))
        })?;
        if version.trim().is_empty() {
            return Err(BoardError::RolloutPromotionBlocked(
                "deployment version is required".to_owned(),
            ));
        }
        let rollout_percentage = RolloutPercentage::new(rollout_percentage)?;
        let pipeline_url = match pipeline_url {
            Some(url) if url.trim().is_empty() => None,
            Some(url) => Some(RolloutPipelineUrl::new(url)?),
            None => None,
        };
        let status = DeploymentStatus::from_str_token(status).ok_or_else(|| {
            BoardError::RolloutPromotionBlocked(format!("invalid deployment status: {status}"))
        })?;
        Ok(Self {
            environment,
            version: version.trim().to_owned(),
            feature_flag,
            rollout_percentage,
            pipeline_url,
            status,
            notes,
        })
    }

    /// Target environment.
    #[must_use]
    pub const fn environment(&self) -> RolloutEnvironment {
        self.environment
    }

    /// Builds a domain deployment (without timestamp).
    #[must_use]
    pub fn into_deployment(self) -> RolloutDeployment {
        let mut dep = RolloutDeployment::new(self.environment, self.version);
        dep.apply_patch(RolloutDeploymentPatch::new(
            dep.version().to_owned(),
            self.feature_flag,
            self.rollout_percentage,
            self.pipeline_url,
            self.status,
            None,
            self.notes,
        ));
        dep
    }
}

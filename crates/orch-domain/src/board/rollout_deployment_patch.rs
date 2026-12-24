//! [`RolloutDeploymentPatch`] — batched field update for deployments.

use super::deployment_status::DeploymentStatus;
use super::rollout_deployment::RolloutDeployment;
use super::rollout_percentage::RolloutPercentage;
use super::rollout_pipeline_url::RolloutPipelineUrl;

/// Mutable deployment fields applied in one operation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RolloutDeploymentPatch {
    pub(crate) version: String,
    pub(crate) feature_flag: String,
    pub(crate) rollout_percentage: RolloutPercentage,
    pub(crate) pipeline_url: Option<RolloutPipelineUrl>,
    pub(crate) status: DeploymentStatus,
    pub(crate) deployed_at: Option<String>,
    pub(crate) notes: String,
}

impl RolloutDeploymentPatch {
    /// Builds a patch from validated domain values.
    #[must_use]
    pub fn new(
        version: String,
        feature_flag: String,
        rollout_percentage: RolloutPercentage,
        pipeline_url: Option<RolloutPipelineUrl>,
        status: DeploymentStatus,
        deployed_at: Option<String>,
        notes: String,
    ) -> Self {
        Self { version, feature_flag, rollout_percentage, pipeline_url, status, deployed_at, notes }
    }

    /// Applies the patch to `deployment`.
    pub fn apply(self, deployment: &mut RolloutDeployment) {
        deployment.apply_patch(self);
    }
}

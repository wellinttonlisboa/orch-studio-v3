//! [`RolloutDeployment`] — versioned deployment in one environment.

use super::deployment_status::DeploymentStatus;
use super::rollout_deployment_patch::RolloutDeploymentPatch;
use super::rollout_environment::RolloutEnvironment;
use super::rollout_percentage::RolloutPercentage;
use super::rollout_pipeline_url::RolloutPipelineUrl;

/// Recorded deployment for homolog or production.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RolloutDeployment {
    environment: RolloutEnvironment,
    version: String,
    feature_flag: String,
    rollout_percentage: RolloutPercentage,
    pipeline_url: Option<RolloutPipelineUrl>,
    status: DeploymentStatus,
    deployed_at: Option<String>,
    notes: String,
}

impl RolloutDeployment {
    /// Creates a new deployment draft.
    #[must_use]
    pub fn new(environment: RolloutEnvironment, version: impl Into<String>) -> Self {
        Self {
            environment,
            version: version.into(),
            feature_flag: String::new(),
            rollout_percentage: RolloutPercentage::full(),
            pipeline_url: None,
            status: DeploymentStatus::Pending,
            deployed_at: None,
            notes: String::new(),
        }
    }

    /// Target environment.
    #[must_use]
    pub const fn environment(&self) -> RolloutEnvironment {
        self.environment
    }

    /// Deployed version label.
    #[must_use]
    pub fn version(&self) -> &str {
        &self.version
    }

    /// Feature flag key or description.
    #[must_use]
    pub fn feature_flag(&self) -> &str {
        &self.feature_flag
    }

    /// Rollout percentage.
    #[must_use]
    pub const fn rollout_percentage(&self) -> RolloutPercentage {
        self.rollout_percentage
    }

    /// CI/CD pipeline URL when set.
    #[must_use]
    pub fn pipeline_url(&self) -> Option<&RolloutPipelineUrl> {
        self.pipeline_url.as_ref()
    }

    /// Deployment status.
    #[must_use]
    pub const fn status(&self) -> DeploymentStatus {
        self.status
    }

    /// ISO-8601 timestamp when deployed (opaque string from the clock port).
    #[must_use]
    pub fn deployed_at(&self) -> Option<&str> {
        self.deployed_at.as_deref()
    }

    /// Operator notes.
    #[must_use]
    pub fn notes(&self) -> &str {
        &self.notes
    }

    /// Replaces mutable fields from a patch value object.
    pub fn apply_patch(&mut self, patch: RolloutDeploymentPatch) {
        self.version = patch.version;
        self.feature_flag = patch.feature_flag;
        self.rollout_percentage = patch.rollout_percentage;
        self.pipeline_url = patch.pipeline_url;
        self.status = patch.status;
        self.deployed_at = patch.deployed_at;
        self.notes = patch.notes;
    }
}

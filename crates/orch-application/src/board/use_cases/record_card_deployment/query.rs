//! Query for [`super::handler::RecordCardDeploymentHandler`].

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

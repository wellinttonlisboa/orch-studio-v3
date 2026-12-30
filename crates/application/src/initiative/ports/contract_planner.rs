//! [`ContractPlanner`].

use async_trait::async_trait;
use domain::Initiative;

use crate::initiative::PlannedContract;
use crate::shared::ports::PortError;

/// Planning agent that drafts the shared contract.
#[async_trait]
pub trait ContractPlanner: Send + Sync {
    /// Drafts OpenAPI, Avro, types, and the execution plan. No child card starts.
    async fn plan(
        &self,
        initiative: &Initiative,
        output_dir: &str,
    ) -> Result<PlannedContract, PortError>;
}

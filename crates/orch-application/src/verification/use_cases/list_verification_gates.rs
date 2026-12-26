//! [`ListVerificationGatesHandler`].

use crate::shared::ports::PortError;
use crate::verification::ports::VerificationGateRepository;
use orch_domain::{CardStage, ProjectId, VerificationGate};

/// Filters for listing verification gates.
pub struct ListVerificationGatesQuery {
    /// Owning project id token.
    pub project_id: String,
    /// Optional journey stage filter token.
    pub stage: Option<String>,
}

/// Listed gates for a project.
pub struct ListVerificationGatesOutput {
    /// Matching gate configurations.
    pub gates: Vec<VerificationGate>,
}

/// Lists verification gate configurations.
pub struct ListVerificationGatesHandler<'a> {
    gates: &'a dyn VerificationGateRepository,
}

impl<'a> ListVerificationGatesHandler<'a> {
    /// Creates a handler backed by `gates`.
    #[must_use]
    pub const fn new(gates: &'a dyn VerificationGateRepository) -> Self {
        Self { gates }
    }

    /// Returns gate configurations matching the query filters.
    pub async fn handle(
        &self,
        query: ListVerificationGatesQuery,
    ) -> Result<ListVerificationGatesOutput, PortError> {
        let project_id =
            ProjectId::new(query.project_id).map_err(|e| PortError::Validation(e.to_string()))?;
        let stage = query.stage.as_deref().map(parse_stage).transpose()?;
        let gates = self.gates.list(&project_id, stage).await?;
        Ok(ListVerificationGatesOutput { gates })
    }
}

fn parse_stage(raw: &str) -> Result<CardStage, PortError> {
    CardStage::from_work_token(raw)
        .ok_or_else(|| PortError::Validation(format!("invalid stage: {raw}")))
}

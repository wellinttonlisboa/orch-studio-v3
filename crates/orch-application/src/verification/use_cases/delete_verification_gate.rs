//! [`DeleteVerificationGateHandler`].

use crate::shared::ports::PortError;
use crate::verification::ports::VerificationGateRepository;
use orch_domain::{ProjectId, VerificationGateId};

/// Input for deleting one verification gate.
pub struct DeleteVerificationGateQuery {
    /// Owning project id token.
    pub project_id: String,
    /// Gate id token to remove.
    pub gate_id: String,
}

/// Deletes a verification gate from a project.
pub struct DeleteVerificationGateHandler<'a> {
    gates: &'a dyn VerificationGateRepository,
}

impl<'a> DeleteVerificationGateHandler<'a> {
    /// Creates a handler backed by `gates`.
    #[must_use]
    pub const fn new(gates: &'a dyn VerificationGateRepository) -> Self {
        Self { gates }
    }

    /// Removes the gate identified by the query.
    pub async fn handle(&self, query: DeleteVerificationGateQuery) -> Result<(), PortError> {
        let project_id =
            ProjectId::new(query.project_id).map_err(|e| PortError::Validation(e.to_string()))?;
        let gate_id = VerificationGateId::new(query.gate_id)
            .map_err(|e| PortError::Validation(e.to_string()))?;
        self.gates.delete(&project_id, &gate_id).await
    }
}

//! [`UpsertVerificationGateHandler`].

use orch_domain::{
    CardJourneyStep, ProjectId, StopLimits, VerificationGate, VerificationGateCreateParams,
    VerificationGateId,
};

use super::query::UpsertVerificationGateQuery;
use crate::shared::ports::PortError;
use crate::verification::ports::VerificationGateRepository;

/// Upserts one verification gate configuration.
pub struct UpsertVerificationGateHandler<'a> {
    gates: &'a dyn VerificationGateRepository,
}

impl<'a> UpsertVerificationGateHandler<'a> {
    /// Creates a handler backed by `gates`.
    #[must_use]
    pub const fn new(gates: &'a dyn VerificationGateRepository) -> Self {
        Self { gates }
    }

    /// Creates or updates the gate from the query payload.
    pub async fn handle(&self, query: UpsertVerificationGateQuery) -> Result<(), PortError> {
        let project_id =
            ProjectId::new(query.project_id).map_err(|e| PortError::Validation(e.to_string()))?;
        let id =
            VerificationGateId::new(query.id).map_err(|e| PortError::Validation(e.to_string()))?;
        let stage = CardJourneyStep::from_str_token(&query.stage).ok_or_else(|| {
            PortError::Validation(format!("invalid journey step: {}", query.stage))
        })?;
        let stop_limits =
            StopLimits::new(query.max_attempts, query.no_progress_window, query.timeout_secs)
                .map_err(|e| PortError::Validation(e.to_string()))?;
        let gate = VerificationGate::new(VerificationGateCreateParams {
            id,
            project_id,
            stage,
            name: query.name,
            command: query.command,
            stop_limits,
            enabled: query.enabled,
            blocking: query.blocking,
            rubric_criteria: query.rubric_criteria,
        })
        .map_err(|e| PortError::Validation(e.to_string()))?;
        self.gates.upsert(&gate).await
    }
}

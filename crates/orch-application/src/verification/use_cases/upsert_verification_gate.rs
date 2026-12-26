//! [`UpsertVerificationGateHandler`].

use crate::shared::ports::PortError;
use crate::verification::ports::VerificationGateRepository;
use orch_domain::{
    CardStage, ProjectId, StopLimits, VerificationGate, VerificationGateCreateParams,
    VerificationGateId,
};

/// Payload for creating or updating a verification gate.
pub struct UpsertVerificationGateQuery {
    /// Gate id token.
    pub id: String,
    /// Owning project id token.
    pub project_id: String,
    /// Journey stage token.
    pub stage: String,
    /// Display name.
    pub name: String,
    /// Shell command to run.
    pub command: String,
    /// Maximum attempts per run.
    pub max_attempts: u32,
    /// No-progress window for stop policy.
    pub no_progress_window: u32,
    /// Per-attempt timeout in seconds.
    pub timeout_secs: u64,
    /// Whether the gate is active.
    pub enabled: bool,
    /// Whether failure blocks stage transition.
    pub blocking: bool,
    /// Optional rubric criterion ids.
    pub rubric_criteria: Vec<String>,
}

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
        let stage = CardStage::from_work_token(&query.stage)
            .ok_or_else(|| PortError::Validation(format!("invalid stage: {}", query.stage)))?;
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

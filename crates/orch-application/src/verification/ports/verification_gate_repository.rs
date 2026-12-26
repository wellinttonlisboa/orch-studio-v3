//! [`VerificationGateRepository`] outbound port.

use async_trait::async_trait;
use orch_domain::{CardJourneyStep, ProjectId, VerificationGate, VerificationGateId};

use crate::shared::ports::PortError;

/// Persisted verification gate configuration.
#[async_trait]
pub trait VerificationGateRepository: Send + Sync {
    /// Lists gates for a project, optionally filtered by journey stage.
    async fn list(
        &self,
        project_id: &ProjectId,
        stage: Option<CardJourneyStep>,
    ) -> Result<Vec<VerificationGate>, PortError>;

    /// Finds one gate by id within a project.
    async fn get(
        &self,
        project_id: &ProjectId,
        gate_id: &VerificationGateId,
    ) -> Result<Option<VerificationGate>, PortError>;

    /// Inserts or updates a gate.
    async fn upsert(&self, gate: &VerificationGate) -> Result<(), PortError>;

    /// Deletes a gate by id.
    async fn delete(
        &self,
        project_id: &ProjectId,
        gate_id: &VerificationGateId,
    ) -> Result<(), PortError>;
}

//! [`VerificationGateCreateParams`] for constructing gates.

use crate::board::CardStage;
use crate::project::ProjectId;

use super::stop_limits::StopLimits;
use super::verification_gate_id::VerificationGateId;

/// Validated inputs for [`super::VerificationGate::new`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VerificationGateCreateParams {
    /// Gate id.
    pub id: VerificationGateId,
    /// Owning project.
    pub project_id: ProjectId,
    /// Journey stage.
    pub stage: CardStage,
    /// Display name.
    pub name: String,
    /// Shell command.
    pub command: String,
    /// Stop limits.
    pub stop_limits: StopLimits,
    /// Enabled flag.
    pub enabled: bool,
    /// Blocking flag.
    pub blocking: bool,
    /// Rubric criteria labels.
    pub rubric_criteria: Vec<String>,
    /// Whether a person of this computer let the command run.
    pub confirmed: bool,
}

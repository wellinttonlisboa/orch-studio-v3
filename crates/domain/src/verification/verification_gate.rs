//! [`VerificationGate`] aggregate.

use crate::board::CardStage;
use crate::project::ProjectId;

use super::error::VerificationError;
use super::stop_limits::StopLimits;
use super::verification_gate_create_params::VerificationGateCreateParams;
use super::verification_gate_id::VerificationGateId;

/// Project-scoped verification gate bound to a journey stage.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VerificationGate {
    id: VerificationGateId,
    project_id: ProjectId,
    stage: CardStage,
    name: String,
    command: String,
    stop_limits: StopLimits,
    enabled: bool,
    confirmed: bool,
    blocking: bool,
    rubric_criteria: Vec<String>,
}

impl VerificationGate {
    /// Constructs a gate with validated fields.
    pub fn new(params: VerificationGateCreateParams) -> Result<Self, VerificationError> {
        if params.name.trim().is_empty() || params.name.len() > 120 {
            return Err(VerificationError::InvalidGate("name".into()));
        }
        if params.command.trim().is_empty() || params.command.len() > 8_192 {
            return Err(VerificationError::InvalidGate("command".into()));
        }
        let rubric_criteria: Vec<String> = params
            .rubric_criteria
            .into_iter()
            .map(|c| c.trim().to_owned())
            .filter(|c| !c.is_empty())
            .take(32)
            .collect();
        Ok(Self {
            id: params.id,
            project_id: params.project_id,
            stage: params.stage,
            name: params.name,
            command: params.command,
            stop_limits: params.stop_limits,
            enabled: params.enabled,
            confirmed: params.confirmed,
            blocking: params.blocking,
            rubric_criteria,
        })
    }

    /// Gate id.
    #[must_use]
    pub fn id(&self) -> &VerificationGateId {
        &self.id
    }

    /// Owning project id.
    #[must_use]
    pub fn project_id(&self) -> &ProjectId {
        &self.project_id
    }

    /// Journey stage this gate applies to.
    #[must_use]
    pub const fn stage(&self) -> CardStage {
        self.stage
    }

    /// Display name.
    #[must_use]
    pub fn name(&self) -> &str {
        &self.name
    }

    /// Shell command executed each attempt.
    #[must_use]
    pub fn command(&self) -> &str {
        &self.command
    }

    /// Bounded loop stop limits.
    #[must_use]
    pub const fn stop_limits(&self) -> StopLimits {
        self.stop_limits
    }

    /// Whether the gate can be run.
    #[must_use]
    pub const fn enabled(&self) -> bool {
        self.enabled
    }

    /// Whether a failing run blocks journey progression.
    #[must_use]
    pub const fn blocking(&self) -> bool {
        self.blocking
    }

    /// Optional rubric checklist labels for review stages.
    #[must_use]
    pub fn rubric_criteria(&self) -> &[String] {
        &self.rubric_criteria
    }

    /// Whether a person of this computer let the command run. One that arrives with the repository
    /// waits for that.
    #[must_use]
    pub const fn confirmed(&self) -> bool {
        self.confirmed
    }
}

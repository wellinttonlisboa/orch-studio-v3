//! [`FileVerificationGateRepository`].

use std::sync::Arc;

use application::project::ports::TrustedCommands;
use application::shared::ports::PortError;
use application::verification::ports::VerificationGateRepository;
use domain::{
    CardStage, ProjectId, StopLimits, VerificationGate, VerificationGateCreateParams,
    VerificationGateId,
};
use serde::{Deserialize, Serialize};

use crate::project::ProjectFiles;
use crate::shared::stored_stage::stored_work_stage;

pub const VERIFICATION_GATES_FILE: &str = "verification-gates.json";

#[derive(Debug, Default, Serialize, Deserialize)]
struct GatesFile {
    #[serde(default)]
    gates: Vec<StoredGate>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct StoredGate {
    id: String,
    stage: String,
    name: String,
    command: String,
    max_attempts: u32,
    no_progress_window: u32,
    timeout_secs: u64,
    enabled: bool,
    blocking: bool,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    rubric: Vec<String>,
}

impl StoredGate {
    fn new(gate: &VerificationGate) -> Self {
        let limits = gate.stop_limits();
        Self {
            id: gate.id().as_str().to_owned(),
            stage: gate.stage().as_str().to_owned(),
            name: gate.name().to_owned(),
            command: gate.command().to_owned(),
            max_attempts: limits.max_attempts(),
            no_progress_window: limits.no_progress_window(),
            timeout_secs: limits.timeout_secs(),
            enabled: gate.enabled(),
            blocking: gate.blocking(),
            rubric: gate.rubric_criteria().to_vec(),
        }
    }

    fn restore(
        self,
        project_id: &ProjectId,
        confirmed: bool,
    ) -> Result<VerificationGate, PortError> {
        let stage = stored_work_stage(&self.stage)
            .ok_or_else(|| PortError::Repository("verification: invalid stage".to_owned()))?;
        let limits = StopLimits::new(self.max_attempts, self.no_progress_window, self.timeout_secs);
        VerificationGate::new(VerificationGateCreateParams {
            id: VerificationGateId::new(self.id).map_err(PortError::rejected)?,
            project_id: project_id.clone(),
            stage,
            name: self.name,
            command: self.command,
            stop_limits: limits.map_err(PortError::rejected)?,
            enabled: self.enabled,
            blocking: self.blocking,
            rubric_criteria: self.rubric,
            confirmed,
        })
        .map_err(PortError::rejected)
    }
}

/// Checks of a project in its repository, that the team shares.
pub struct FileVerificationGateRepository {
    files: ProjectFiles,
    trusted: Arc<dyn TrustedCommands>,
}

impl FileVerificationGateRepository {
    /// Creates the repository.
    #[must_use]
    pub const fn new(files: ProjectFiles, trusted: Arc<dyn TrustedCommands>) -> Self {
        Self { files, trusted }
    }
}

#[async_trait::async_trait]
impl VerificationGateRepository for FileVerificationGateRepository {
    async fn list(
        &self,
        project_id: &ProjectId,
        stage: Option<CardStage>,
    ) -> Result<Vec<VerificationGate>, PortError> {
        let file: GatesFile = self.files.read(project_id, VERIFICATION_GATES_FILE).await?;
        let commands: Vec<_> = file.gates.iter().map(|own| own.command.clone()).collect();
        let trusted = self.trusted.are_trusted(project_id, &commands).await?;
        let rows = file.gates.into_iter().zip(trusted);
        let mut gates: Vec<_> = rows
            .map(|(row, trusted)| row.restore(project_id, trusted))
            .collect::<Result<_, _>>()?;
        gates.retain(|own| stage.is_none_or(|stage| own.stage() == stage));
        gates.sort_by(|one, two| one.stage().cmp(&two.stage()).then(one.name().cmp(two.name())));
        Ok(gates)
    }

    async fn get(
        &self,
        project_id: &ProjectId,
        gate_id: &VerificationGateId,
    ) -> Result<Option<VerificationGate>, PortError> {
        let gates = self.list(project_id, None).await?;
        Ok(gates.into_iter().find(|own| own.id() == gate_id))
    }

    async fn upsert(&self, gate: &VerificationGate) -> Result<(), PortError> {
        let (project_id, row) = (gate.project_id(), StoredGate::new(gate));
        self.files
            .change(project_id, VERIFICATION_GATES_FILE, |file: &mut GatesFile| {
                match file.gates.iter_mut().find(|own| own.id == row.id) {
                    Some(own) => *own = row,
                    None => file.gates.push(row),
                }
                Ok(())
            })
            .await?;
        if gate.confirmed() {
            self.trusted.trust(project_id, gate.command()).await?;
        }
        Ok(())
    }

    async fn delete(
        &self,
        project_id: &ProjectId,
        gate_id: &VerificationGateId,
    ) -> Result<(), PortError> {
        self.files
            .change(project_id, VERIFICATION_GATES_FILE, |file: &mut GatesFile| {
                let before = file.gates.len();
                file.gates.retain(|own| own.id != gate_id.as_str());
                if before == file.gates.len() {
                    return Err(PortError::missing("verification.gate_not_found", ""));
                }
                Ok(())
            })
            .await
    }
}

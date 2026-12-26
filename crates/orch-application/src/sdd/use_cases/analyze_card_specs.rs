//! Handler for constitution / spec analyze gate.

use crate::board::ports::BoardRepository;
use crate::sdd::ports::SpecKitStore;
use crate::shared::ports::PortError;
use orch_domain::{CardId, ProjectId, SpecAnalyzeReport, SpecArtifactPath, run_spec_analyze_gate};

/// Runs analyze on standard artifacts for a card.
pub struct AnalyzeCardSpecsQuery {
    /// Project id.
    pub project_id: String,
    /// Card id.
    pub card_id: String,
}

/// Analyze gate report.
pub struct AnalyzeCardSpecsOutput {
    /// Gate results.
    pub report: SpecAnalyzeReport,
}

/// Runs the deterministic analyze gate for a card.
pub struct AnalyzeCardSpecsHandler<'a> {
    boards: &'a dyn BoardRepository,
    specs: &'a dyn SpecKitStore,
}

impl<'a> AnalyzeCardSpecsHandler<'a> {
    /// Constructs the handler.
    #[must_use]
    pub const fn new(boards: &'a dyn BoardRepository, specs: &'a dyn SpecKitStore) -> Self {
        Self { boards, specs }
    }

    /// Runs analyze gate.
    pub async fn handle(
        &self,
        query: AnalyzeCardSpecsQuery,
    ) -> Result<AnalyzeCardSpecsOutput, PortError> {
        let project_id =
            ProjectId::new(query.project_id).map_err(|e| PortError::Validation(e.to_string()))?;
        let card_id =
            CardId::new(query.card_id).map_err(|e| PortError::Validation(e.to_string()))?;
        let board = self.boards.load(&project_id).await?;
        let card = board
            .card(&card_id)
            .ok_or_else(|| PortError::Validation("card not found".to_owned()))?;
        let spec_path =
            SpecArtifactPath::new("spec.md").map_err(|e| PortError::Validation(e.to_string()))?;
        let plan_path =
            SpecArtifactPath::new("plan.md").map_err(|e| PortError::Validation(e.to_string()))?;
        let tasks_path =
            SpecArtifactPath::new("tasks.md").map_err(|e| PortError::Validation(e.to_string()))?;
        let spec_md = self.specs.read(&project_id, card, &spec_path).await.ok();
        let plan_md = self.specs.read(&project_id, card, &plan_path).await.ok();
        let tasks_md = self.specs.read(&project_id, card, &tasks_path).await.ok();
        let constitution = self.specs.read_constitution(&project_id).await?;
        let report = run_spec_analyze_gate(
            spec_md.as_deref(),
            plan_md.as_deref(),
            tasks_md.as_deref(),
            constitution.as_deref(),
        );
        Ok(AnalyzeCardSpecsOutput { report })
    }
}

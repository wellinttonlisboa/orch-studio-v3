//! [`AutomationActionExecutor`] runs configured side effects.

use async_trait::async_trait;
use orch_domain::{AutomationActionKind, AutomationRunStatus};

use crate::shared::ports::PortError;

/// Inputs for one automation side effect.
#[derive(Debug, Clone)]
pub struct AutomationActionRequest {
    /// Action to perform.
    pub action_kind: AutomationActionKind,
    /// Optional gate id, shell command, sprint id, or notification title.
    pub action_payload: Option<String>,
    /// Project scope when relevant.
    pub project_id: Option<String>,
    /// Card scope when relevant.
    pub card_id: Option<String>,
    /// Human-readable source label for journal rows.
    pub source_label: String,
}

/// Outcome of executing an automation action.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AutomationActionResult {
    /// Succeeded, failed, or skipped.
    pub status: AutomationRunStatus,
    /// Short redaction-ready summary.
    pub summary: String,
    /// Wall time in milliseconds.
    pub duration_ms: u64,
}

/// Runs automation side effects (doctor, gates, commands, journal notes).
#[async_trait]
pub trait AutomationActionExecutor: Send + Sync {
    /// Executes `request` and returns status + summary.
    async fn execute(
        &self,
        request: AutomationActionRequest,
    ) -> Result<AutomationActionResult, PortError>;
}

//! Tokio-backed [`AutomationActionExecutor`].

use std::sync::Arc;
use std::time::Instant;

use orch_application::agent::ports::AgentRegistry;
use orch_application::automations::ports::{
    AutomationActionExecutor, AutomationActionRequest, AutomationActionResult,
};
use orch_application::board::ports::BoardRepository;
use orch_application::doctor::ports::EnvironmentProbe;
use orch_application::doctor::use_cases::run_doctor::{RunDoctorHandler, RunDoctorQuery};
use orch_application::git::ports::GitWorkspaceInspector;
use orch_application::journal::ports::JournalEntryRepository;
use orch_application::project::ports::{
    OrchProjectConfigReader, ProjectRepository, WorkspaceInspector,
};
use orch_application::settings::ports::UsagePrivacySettingsRepository;
use orch_application::shared::ports::{Clock, PortError};
use orch_application::sprints::ports::SprintRepository;
use orch_application::sprints::use_cases::compute_sprint_report::{
    ComputeSprintReportHandler, ComputeSprintReportQuery,
};
use orch_application::stage_hook::ports::StageHookRunnerPort;
use orch_application::vault::ports::VaultSecretRedactionSourcePort;
use orch_application::verification::ports::{
    VerificationGateRepository, VerificationRunRepository, VerificationRunnerPort,
};
use orch_application::verification::use_cases::{
    RunVerificationGateHandler, RunVerificationGateQuery,
};
use orch_application::worktree::ports::WorktreeMetadataRepository;
use orch_application::worktree::{
    resolve_card_command_working_directory, resolve_project_command_working_directory,
};
use orch_domain::{
    AutomationActionKind, AutomationRunStatus, CardId, CheckSeverity, GateOutcome, HealthStatus,
    ProjectId,
};

const DEFAULT_COMMAND_TIMEOUT_SECS: u64 = 300;

/// Dependencies for [`TokioAutomationActionExecutor`].
pub struct AutomationActionExecutorDeps {
    pub environment: Arc<dyn EnvironmentProbe>,
    pub agents: Arc<dyn AgentRegistry>,
    pub clock: Arc<dyn Clock>,
    pub projects: Arc<dyn ProjectRepository>,
    pub inspector: Arc<dyn WorkspaceInspector>,
    pub git_inspector: Arc<dyn GitWorkspaceInspector>,
    pub project_config: Arc<dyn OrchProjectConfigReader>,
    pub verification_gates: Arc<dyn VerificationGateRepository>,
    pub verification_runs: Arc<dyn VerificationRunRepository>,
    pub verification_runner: Arc<dyn VerificationRunnerPort>,
    pub journal: Arc<dyn JournalEntryRepository>,
    pub usage_privacy: Arc<dyn UsagePrivacySettingsRepository>,
    pub vault_redaction: Arc<dyn VaultSecretRedactionSourcePort>,
    pub worktrees: Arc<dyn WorktreeMetadataRepository>,
    pub stage_hook_runner: Arc<dyn StageHookRunnerPort>,
    pub boards: Arc<dyn BoardRepository>,
    pub sprints: Arc<dyn SprintRepository>,
}

/// Executes automation side effects using application handlers.
pub struct TokioAutomationActionExecutor {
    deps: AutomationActionExecutorDeps,
}

impl TokioAutomationActionExecutor {
    #[must_use]
    pub fn new(deps: AutomationActionExecutorDeps) -> Self {
        Self { deps }
    }
}

#[async_trait::async_trait]
impl AutomationActionExecutor for TokioAutomationActionExecutor {
    async fn execute(
        &self,
        request: AutomationActionRequest,
    ) -> Result<AutomationActionResult, PortError> {
        let started = Instant::now();
        let (status, summary) = match request.action_kind {
            AutomationActionKind::RunDoctor => self.run_doctor(&request).await?,
            AutomationActionKind::RunVerificationGate => {
                self.run_verification_gate(&request).await?
            }
            AutomationActionKind::RunCommand => self.run_command(&request).await?,
            AutomationActionKind::CreateSprintDigest => self.create_sprint_digest(&request).await?,
            AutomationActionKind::NotifyNeedsYou => {
                let title = request
                    .action_payload
                    .clone()
                    .filter(|value| !value.trim().is_empty())
                    .unwrap_or_else(|| format!("Needs you: {}", request.source_label));
                (AutomationRunStatus::Succeeded, title)
            }
        };
        let duration_ms = u64::try_from(started.elapsed().as_millis()).unwrap_or(u64::MAX);
        Ok(AutomationActionResult { status, summary, duration_ms })
    }
}

impl TokioAutomationActionExecutor {
    async fn run_doctor(
        &self,
        request: &AutomationActionRequest,
    ) -> Result<(AutomationRunStatus, String), PortError> {
        let project_doctor = request.project_id.is_some();
        let handler = RunDoctorHandler::new(
            self.deps.environment.as_ref(),
            self.deps.agents.as_ref(),
            self.deps.clock.as_ref(),
            if project_doctor { Some(self.deps.projects.as_ref()) } else { None },
            self.deps.inspector.as_ref(),
            if project_doctor { Some(self.deps.git_inspector.as_ref()) } else { None },
            if project_doctor { Some(self.deps.project_config.as_ref()) } else { None },
        );
        let out = handler.handle(RunDoctorQuery { project_id: request.project_id.clone() }).await?;
        let fails = out
            .report
            .checks()
            .iter()
            .filter(|check| check.severity() == CheckSeverity::Fail)
            .count();
        let status =
            if fails > 0 { AutomationRunStatus::Failed } else { AutomationRunStatus::Succeeded };
        let overall = match out.report.overall_status() {
            HealthStatus::Healthy => "healthy",
            HealthStatus::Degraded => "degraded",
            HealthStatus::Unhealthy => "unhealthy",
        };
        Ok((
            status,
            format!(
                "doctor {overall}: pass={} warn={} fail={}",
                out.report.pass_count(),
                out.report.warn_count(),
                out.report.fail_count()
            ),
        ))
    }

    async fn run_verification_gate(
        &self,
        request: &AutomationActionRequest,
    ) -> Result<(AutomationRunStatus, String), PortError> {
        use orch_application::journal::use_cases::record_journal_entry::JournalWriteDeps;
        let project_id = request
            .project_id
            .clone()
            .ok_or_else(|| PortError::Validation("project_id required".into()))?;
        let card_id = request
            .card_id
            .clone()
            .ok_or_else(|| PortError::Validation("card_id required".into()))?;
        let gate_id =
            request.action_payload.as_deref().filter(|value| !value.trim().is_empty()).ok_or_else(
                || PortError::Validation("gate_id required in action_payload".into()),
            )?;
        let journal_write = JournalWriteDeps::new(
            self.deps.journal.as_ref(),
            self.deps.usage_privacy.as_ref(),
            self.deps.vault_redaction.as_ref(),
        );
        let handler = RunVerificationGateHandler::new(
            self.deps.verification_gates.as_ref(),
            self.deps.verification_runs.as_ref(),
            self.deps.verification_runner.as_ref(),
            journal_write,
            self.deps.projects.as_ref(),
            self.deps.worktrees.as_ref(),
            self.deps.clock.as_ref(),
        );
        let out = handler
            .handle(RunVerificationGateQuery { project_id, card_id, gate_id: gate_id.to_owned() })
            .await?;
        let status = if out.run.outcome() == GateOutcome::Passed {
            AutomationRunStatus::Succeeded
        } else {
            AutomationRunStatus::Failed
        };
        Ok((status, format!("verification gate {}", out.run.gate_id().as_str())))
    }

    async fn run_command(
        &self,
        request: &AutomationActionRequest,
    ) -> Result<(AutomationRunStatus, String), PortError> {
        let project_id = request
            .project_id
            .as_ref()
            .ok_or_else(|| PortError::Validation("project_id required".into()))?;
        let command =
            request.action_payload.as_deref().filter(|value| !value.trim().is_empty()).ok_or_else(
                || PortError::Validation("command required in action_payload".into()),
            )?;
        let pid =
            ProjectId::new(project_id.clone()).map_err(|e| PortError::Validation(e.to_string()))?;
        let working_directory = if let Some(card_id_raw) = request.card_id.as_ref() {
            let card_id = CardId::new(card_id_raw.clone())
                .map_err(|e| PortError::Validation(e.to_string()))?;
            resolve_card_command_working_directory(
                self.deps.projects.as_ref(),
                self.deps.worktrees.as_ref(),
                &pid,
                &card_id,
            )
            .await?
        } else {
            resolve_project_command_working_directory(self.deps.projects.as_ref(), &pid).await?
        };
        let result = self
            .deps
            .stage_hook_runner
            .run_command(&working_directory, command, DEFAULT_COMMAND_TIMEOUT_SECS)
            .await?;
        let summary = if result.stderr.is_empty() {
            result.stdout
        } else {
            format!("{}\n{}", result.stdout, result.stderr)
        };
        let status = if result.timed_out || result.exit_code != 0 {
            AutomationRunStatus::Failed
        } else {
            AutomationRunStatus::Succeeded
        };
        Ok((status, summary))
    }

    async fn create_sprint_digest(
        &self,
        request: &AutomationActionRequest,
    ) -> Result<(AutomationRunStatus, String), PortError> {
        let project_id = request
            .project_id
            .clone()
            .ok_or_else(|| PortError::Validation("project_id required".into()))?;
        let sprint_id =
            request.action_payload.clone().filter(|value| !value.trim().is_empty()).ok_or_else(
                || PortError::Validation("sprint_id required in action_payload".into()),
            )?;
        let handler =
            ComputeSprintReportHandler::new(self.deps.boards.as_ref(), self.deps.sprints.as_ref());
        let out = handler
            .handle(ComputeSprintReportQuery {
                scope_kind: "project".to_owned(),
                project_id: Some(project_id),
                sprint_id,
            })
            .await?;
        let report = out.report;
        let summary = format!(
            "sprint digest {}: linked={} done={} ratio={:.2}",
            report.sprint_id().as_str(),
            report.total_linked_cards(),
            report.done_count(),
            report.completion_ratio()
        );
        Ok((AutomationRunStatus::Succeeded, summary))
    }
}

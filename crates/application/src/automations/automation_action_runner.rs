//! [`AutomationActionRunner`].

use std::sync::Arc;

use crate::agent::ports::InstalledAgentsStore;
use crate::board::ports::BoardRepository;
use crate::doctor::ports::EnvironmentProbe;
use crate::doctor::use_cases::project_facts::ProjectFactsReader;
use crate::doctor::use_cases::run_doctor::{RunDoctorHandler, RunDoctorQuery};
use crate::git::ports::GitWorkspaceInspector;
use crate::journal::ports::JournalEntryRepository;
use crate::project::ports::{ProjectConfigReader, ProjectRepository, WorkspaceInspector};
use crate::settings::ports::UsagePrivacySettingsRepository;
use crate::shared::ports::{Clock, PortError};
use crate::sprints::ports::SprintRepository;
use crate::sprints::use_cases::compute_sprint_report::{
    ComputeSprintReportHandler, ComputeSprintReportQuery,
};
use crate::stage_hook::ports::StageHookRunnerPort;
use crate::vault::ports::VaultSecretRedactionSourcePort;
use crate::verification::ports::{
    VerificationGateRepository, VerificationRunRepository, VerificationRunnerPort,
};
use crate::verification::use_cases::{RunVerificationGateHandler, RunVerificationGateQuery};
use crate::worktree::ports::WorktreeMetadataRepository;
use crate::worktree::{
    resolve_card_command_working_directory, resolve_project_command_working_directory,
};
use domain::{
    ActivityText, AutomationActionKind, AutomationRunStatus, CardId, CheckSeverity, GateOutcome,
    ProjectId,
};

const DEFAULT_COMMAND_TIMEOUT_SECS: u64 = 300;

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
    pub summary: ActivityText,
    /// Wall time in milliseconds.
    pub duration_ms: u64,
}

/// What the actions work with.
pub struct AutomationActionDeps {
    /// Checks of this machine, for the doctor.
    pub environment: Arc<dyn EnvironmentProbe>,
    /// Agent CLIs, for the doctor.
    pub agents: Arc<dyn InstalledAgentsStore>,
    /// Time.
    pub clock: Arc<dyn Clock>,
    /// Registered projects.
    pub projects: Arc<dyn ProjectRepository>,
    /// State of a project folder.
    pub inspector: Arc<dyn WorkspaceInspector>,
    /// State of a git repository.
    pub git_inspector: Arc<dyn GitWorkspaceInspector>,
    /// Settings stored in a project.
    pub project_config: Arc<dyn ProjectConfigReader>,
    /// Verification gates.
    pub verification_gates: Arc<dyn VerificationGateRepository>,
    /// Results of verification gates.
    pub verification_runs: Arc<dyn VerificationRunRepository>,
    /// Runs the command of a gate.
    pub verification_runner: Arc<dyn VerificationRunnerPort>,
    /// Journal.
    pub journal: Arc<dyn JournalEntryRepository>,
    /// Whether secrets are removed from the journal.
    pub usage_privacy: Arc<dyn UsagePrivacySettingsRepository>,
    /// Secrets to remove from the journal.
    pub vault_redaction: Arc<dyn VaultSecretRedactionSourcePort>,
    /// Worktrees where commands of a card run.
    pub worktrees: Arc<dyn WorktreeMetadataRepository>,
    /// Runs commands.
    pub stage_hook_runner: Arc<dyn StageHookRunnerPort>,
    /// Boards, for the sprint digest.
    pub boards: Arc<dyn BoardRepository>,
    /// Sprints, for the digest.
    pub sprints: Arc<dyn SprintRepository>,
}

/// Performs automation actions (doctor, gates, commands, digests) through the use cases.
pub struct AutomationActionRunner {
    deps: AutomationActionDeps,
}

impl AutomationActionRunner {
    /// Creates the runner.
    #[must_use]
    pub const fn new(deps: AutomationActionDeps) -> Self {
        Self { deps }
    }
}

impl AutomationActionRunner {
    /// Performs the action and tells how it went.
    pub async fn execute(
        &self,
        request: AutomationActionRequest,
    ) -> Result<AutomationActionResult, PortError> {
        let started = self.deps.clock.unix_millis();
        let (status, summary) = match request.action_kind {
            AutomationActionKind::RunDoctor => self.run_doctor(&request).await?,
            AutomationActionKind::RunVerificationGate => {
                self.run_verification_gate(&request).await?
            }
            AutomationActionKind::RunCommand => self.run_command(&request).await?,
            AutomationActionKind::CreateSprintDigest => self.create_sprint_digest(&request).await?,
            AutomationActionKind::NotifyNeedsYou => {
                let written = request.action_payload.clone().filter(|own| !own.trim().is_empty());
                let summary = written.map_or_else(
                    || {
                        ActivityText::message("activity.needs_you")
                            .with("name", &request.source_label)
                    },
                    ActivityText::Written,
                );
                (AutomationRunStatus::Succeeded, summary)
            }
        };
        let duration_ms = self.deps.clock.unix_millis().saturating_sub(started);
        Ok(AutomationActionResult { status, summary, duration_ms })
    }
}

impl AutomationActionRunner {
    async fn run_doctor(
        &self,
        request: &AutomationActionRequest,
    ) -> Result<(AutomationRunStatus, ActivityText), PortError> {
        let handler = RunDoctorHandler {
            environment: self.deps.environment.as_ref(),
            agents: self.deps.agents.as_ref(),
            clock: self.deps.clock.as_ref(),
            projects: self.deps.projects.as_ref(),
            facts: ProjectFactsReader {
                inspector: self.deps.inspector.as_ref(),
                git_inspector: self.deps.git_inspector.as_ref(),
                config_reader: self.deps.project_config.as_ref(),
            },
        };
        let query = RunDoctorQuery { project_id: request.project_id.clone(), look_again: true };
        let out = handler.handle(query).await?;
        let fails = out
            .report
            .checks()
            .iter()
            .filter(|check| check.severity() == CheckSeverity::Fail)
            .count();
        let status =
            if fails > 0 { AutomationRunStatus::Failed } else { AutomationRunStatus::Succeeded };
        let summary = ActivityText::message("activity.doctor")
            .with("pass", out.report.pass_count())
            .with("warn", out.report.warn_count())
            .with("fail", out.report.fail_count());
        Ok((status, summary))
    }

    async fn run_verification_gate(
        &self,
        request: &AutomationActionRequest,
    ) -> Result<(AutomationRunStatus, ActivityText), PortError> {
        use crate::journal::use_cases::record_journal_entry::JournalWriteDeps;
        let project_id = request
            .project_id
            .clone()
            .ok_or_else(|| PortError::invalid("automation.needs_project", ""))?;
        let card_id = request
            .card_id
            .clone()
            .ok_or_else(|| PortError::invalid("automation.needs_card", ""))?;
        let gate_id = request
            .action_payload
            .as_deref()
            .filter(|value| !value.trim().is_empty())
            .ok_or_else(|| PortError::invalid("automation.needs_gate", ""))?;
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
        Ok((
            status,
            ActivityText::message("activity.outcome").with("outcome", out.run.outcome().as_str()),
        ))
    }

    async fn run_command(
        &self,
        request: &AutomationActionRequest,
    ) -> Result<(AutomationRunStatus, ActivityText), PortError> {
        let project_id = request
            .project_id
            .as_ref()
            .ok_or_else(|| PortError::invalid("automation.needs_project", ""))?;
        let command = request
            .action_payload
            .as_deref()
            .filter(|value| !value.trim().is_empty())
            .ok_or_else(|| PortError::invalid("automation.needs_command", ""))?;
        let pid = ProjectId::new(project_id.clone()).map_err(PortError::rejected)?;
        let working_directory = if let Some(card_id_raw) = request.card_id.as_ref() {
            let card_id = CardId::new(card_id_raw.clone()).map_err(PortError::rejected)?;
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
        Ok((status, ActivityText::Written(summary)))
    }

    async fn create_sprint_digest(
        &self,
        request: &AutomationActionRequest,
    ) -> Result<(AutomationRunStatus, ActivityText), PortError> {
        let project_id = request
            .project_id
            .clone()
            .ok_or_else(|| PortError::invalid("automation.needs_project", ""))?;
        let sprint_id = request
            .action_payload
            .clone()
            .filter(|value| !value.trim().is_empty())
            .ok_or_else(|| PortError::invalid("automation.needs_sprint", ""))?;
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
        let summary = ActivityText::message("activity.sprint_digest")
            .with("sprint", report.sprint_id().as_str())
            .with("linked", report.total_linked_cards())
            .with("done", report.done_count());
        Ok((AutomationRunStatus::Succeeded, summary))
    }
}

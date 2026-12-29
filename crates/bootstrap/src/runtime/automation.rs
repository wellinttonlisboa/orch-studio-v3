//! Verification, hooks, and automations.

use super::Runtime;
use super::agents::AgentPorts;
use super::board::BoardPorts;
use super::foundation::Foundation;
use super::insight::InsightPorts;
use super::project::ProjectPorts;
use super::records::RecordsPorts;
use super::settings::SettingsPorts;
use super::test_doubles::TestDoubles;
use super::vault::VaultPorts;
use super::worktree::WorktreePorts;
use application::automations::ports::{
    AutomationRunRepository, EventTriggerRepository, RoutineCalendar, ScheduledRoutineRepository,
};
use application::automations::use_cases::{
    ExecuteAutomationActionHandler, RunScheduledRoutineNowHandler, RunScheduledRoutineNowQuery,
    TakeDueRoutinesHandler,
};
use application::automations::{AutomationActionDeps, AutomationActionRunner};
use application::journal::use_cases::record_journal_entry::JournalWriteDeps;
use application::shared::ports::PortError;
use application::stage_hook::ports::{
    StageHookExecutionRepository, StageHookRepository, StageHookRunnerPort,
};
use application::verification::ports::{
    VerificationGateRepository, VerificationRunRepository, VerificationRunnerPort,
};
use application::verification::use_cases::RunVerificationGateHandler;
use infrastructure::automations::{
    LocalRoutineCalendar, SqliteAutomationRunRepository, SqliteEventTriggerRepository,
    SqliteScheduledRoutineRepository,
};
use infrastructure::stage_hook::{
    SharedStageHookRepository, SqliteStageHookExecutionRepository, TokioStageHookRunner,
};
use infrastructure::verification::{
    FileVerificationGateRepository, SqliteVerificationRunRepository, TokioVerificationRunner,
};
use std::sync::Arc;

/// Verification, hooks, and automations.
pub(super) struct AutomationPorts {
    pub(super) verification_gates: Arc<dyn VerificationGateRepository>,
    pub(super) verification_runs: Arc<dyn VerificationRunRepository>,
    pub(super) verification_runner: Arc<dyn VerificationRunnerPort>,
    pub(super) stage_hooks: Arc<dyn StageHookRepository>,
    pub(super) stage_hook_executions: Arc<dyn StageHookExecutionRepository>,
    pub(super) stage_hook_runner: Arc<dyn StageHookRunnerPort>,
    pub(super) event_triggers: Arc<dyn EventTriggerRepository>,
    pub(super) scheduled_routines: Arc<dyn ScheduledRoutineRepository>,
    pub(super) routine_calendar: Arc<dyn RoutineCalendar>,
    pub(super) automation_runs: Arc<dyn AutomationRunRepository>,
    pub(super) automation_action_runner: Arc<AutomationActionRunner>,
}

impl AutomationPorts {
    /// Draws from many contexts, one argument for each.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn wire(
        base: &Foundation,
        agents: &AgentPorts,
        board: &BoardPorts,
        project: &ProjectPorts,
        worktree: &WorktreePorts,
        vault: &VaultPorts,
        records: &RecordsPorts,
        insight: &InsightPorts,
        settings: &SettingsPorts,
        doubles: TestDoubles,
    ) -> Self {
        let verification_gates: Arc<dyn VerificationGateRepository> =
            Arc::new(FileVerificationGateRepository::new(
                project.files.clone(),
                Arc::clone(&project.trusted_commands),
            ));
        let verification_runs: Arc<dyn VerificationRunRepository> =
            Arc::new(SqliteVerificationRunRepository::new(base.database.clone()));
        let verification_runner: Arc<dyn VerificationRunnerPort> =
            doubles.verification_runner.unwrap_or_else(|| Arc::new(TokioVerificationRunner));
        let stage_hooks: Arc<dyn StageHookRepository> = Arc::new(SharedStageHookRepository::new(
            base.database.clone(),
            project.files.clone(),
            Arc::clone(&project.trusted_commands),
        ));
        let stage_hook_executions: Arc<dyn StageHookExecutionRepository> =
            Arc::new(SqliteStageHookExecutionRepository::new(base.database.clone()));
        let stage_hook_runner: Arc<dyn StageHookRunnerPort> =
            doubles.stage_hook_runner.unwrap_or_else(|| Arc::new(TokioStageHookRunner));
        let event_triggers: Arc<dyn EventTriggerRepository> =
            Arc::new(SqliteEventTriggerRepository::new(base.database.clone()));
        let scheduled_routines: Arc<dyn ScheduledRoutineRepository> =
            Arc::new(SqliteScheduledRoutineRepository::new(base.database.clone()));
        let automation_runs: Arc<dyn AutomationRunRepository> =
            Arc::new(SqliteAutomationRunRepository::new(base.database.clone()));
        let automation_action_runner: Arc<AutomationActionRunner> =
            Arc::new(AutomationActionRunner::new(AutomationActionDeps {
                environment: Arc::clone(&insight.environment),
                agents: Arc::clone(&agents.agent_store),
                clock: Arc::clone(&base.clock),
                projects: Arc::clone(&project.projects),
                inspector: Arc::clone(&project.workspace_inspector),
                git_inspector: Arc::clone(&project.git_workspace_inspector),
                project_config: Arc::clone(&project.project_config_reader),
                verification_gates: Arc::clone(&verification_gates),
                verification_runs: Arc::clone(&verification_runs),
                verification_runner: Arc::clone(&verification_runner),
                journal: Arc::clone(&records.journal_entries),
                usage_privacy: Arc::clone(&settings.usage_privacy),
                vault_redaction: Arc::clone(&vault.vault_secret_redaction),
                worktrees: Arc::clone(&worktree.worktrees),
                stage_hook_runner: Arc::clone(&stage_hook_runner),
                boards: Arc::clone(&board.boards),
                sprints: Arc::clone(&board.sprints),
            }));
        Self {
            verification_gates,
            verification_runs,
            verification_runner,
            stage_hooks,
            stage_hook_executions,
            stage_hook_runner,
            event_triggers,
            scheduled_routines,
            routine_calendar: Arc::new(LocalRoutineCalendar),
            automation_runs,
            automation_action_runner,
        }
    }
}

impl Runtime {
    /// Verification gate configuration repository.
    #[must_use]
    pub fn verification_gates(&self) -> &dyn VerificationGateRepository {
        self.automation.verification_gates.as_ref()
    }

    /// Verification gate run timeline repository.
    #[must_use]
    pub fn verification_runs(&self) -> &dyn VerificationRunRepository {
        self.automation.verification_runs.as_ref()
    }

    /// Verification gate command runner.
    #[must_use]
    pub fn verification_runner(&self) -> &dyn VerificationRunnerPort {
        self.automation.verification_runner.as_ref()
    }

    /// Stage hook configuration repository.
    #[must_use]
    pub fn stage_hooks(&self) -> &dyn StageHookRepository {
        self.automation.stage_hooks.as_ref()
    }

    /// Stage hook execution history repository.
    #[must_use]
    pub fn stage_hook_executions(&self) -> &dyn StageHookExecutionRepository {
        self.automation.stage_hook_executions.as_ref()
    }

    /// Stage hook command runner.
    #[must_use]
    pub fn stage_hook_runner(&self) -> &dyn StageHookRunnerPort {
        self.automation.stage_hook_runner.as_ref()
    }

    /// Event trigger configuration repository.
    #[must_use]
    pub fn event_triggers(&self) -> &dyn EventTriggerRepository {
        self.automation.event_triggers.as_ref()
    }

    /// Scheduled routine configuration repository.
    #[must_use]
    pub fn scheduled_routines(&self) -> &dyn ScheduledRoutineRepository {
        self.automation.scheduled_routines.as_ref()
    }

    /// Calendar that schedules follow.
    #[must_use]
    pub fn routine_calendar(&self) -> &dyn RoutineCalendar {
        self.automation.routine_calendar.as_ref()
    }

    /// Runs one routine, now.
    #[must_use]
    pub fn run_scheduled_routine_handler(&self) -> RunScheduledRoutineNowHandler<'_> {
        RunScheduledRoutineNowHandler::new(
            self.scheduled_routines(),
            self.execute_automation_action_handler(),
            self.routine_calendar(),
            self.clock(),
        )
    }

    /// Ids of the routines whose time came. Each one is told once.
    pub async fn take_due_routines(&self) -> Result<Vec<String>, PortError> {
        let calendar = self.routine_calendar();
        TakeDueRoutinesHandler::new(
            self.scheduled_routines(),
            calendar,
            self.clock(),
            self.projects(),
        )
        .handle()
        .await
    }

    /// Runs one routine whose time came. How it went is in its history.
    pub async fn run_due_routine(&self, routine_id: String) -> Result<(), PortError> {
        let query = RunScheduledRoutineNowQuery { routine_id };
        self.run_scheduled_routine_handler().handle(query).await.map(|_| ())
    }

    /// Automation run history repository.
    #[must_use]
    pub fn automation_runs(&self) -> &dyn AutomationRunRepository {
        self.automation.automation_runs.as_ref()
    }

    /// Runs automation side effects (doctor, gates, commands).
    #[must_use]
    pub fn automation_action_runner(&self) -> &AutomationActionRunner {
        self.automation.automation_action_runner.as_ref()
    }

    /// Runs a verification gate for a card.
    #[must_use]
    pub fn run_verification_gate_handler(&self) -> RunVerificationGateHandler<'_> {
        RunVerificationGateHandler::new(
            self.verification_gates(),
            self.verification_runs(),
            self.verification_runner(),
            JournalWriteDeps::new(
                self.journal_entries(),
                self.usage_privacy_settings(),
                self.vault_secret_redaction(),
            ),
            self.projects(),
            self.worktrees(),
            self.clock(),
        )
    }

    /// Pre-wired handler that records automation runs and journal rows.
    #[must_use]
    pub fn execute_automation_action_handler(&self) -> ExecuteAutomationActionHandler<'_> {
        ExecuteAutomationActionHandler::new(
            self.automation_action_runner(),
            self.automation_runs(),
            self.journal_entries(),
            self.usage_privacy_settings(),
            self.vault_secret_redaction(),
            self.clock(),
        )
    }
}

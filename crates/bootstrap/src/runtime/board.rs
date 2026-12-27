//! Board, cards, their runs, and sprints.

use super::Runtime;
use super::agents::AgentPorts;
use super::flow::FlowPorts;
use super::foundation::Foundation;
use super::project::ProjectPorts;
use super::records::RecordsPorts;
use super::settings::SettingsPorts;
use super::test_doubles::TestDoubles;
use super::vault::VaultPorts;
use application::board::ports::{
    AgentRunExecutor, AgentRunHistory, AgentRunOutcomeApplier, BoardRepository, CardArtifactStore,
    CardReviewChecksRunner, CardReviewGitDiff, CardReviewReportStore, CardRolloutStore,
    CardSpecScaffolder, LabelGroupRepository,
};
use application::board::situation::CardSituationReader;
use application::flow::use_cases::evaluate_card_gates::EvaluateCardGatesHandler;
use application::sprints::ports::SprintRepository;
use infrastructure::agent::InstalledAgentCommands;
use infrastructure::board::{
    AgentRunResults, CliAgentRunExecutor, CliCardReviewChecksRunner, CliCardReviewGitDiff,
    DefaultAgentRunOutcomeApplier, FileBoardRepository, FileCardSpecScaffolder,
    FsCardArtifactStore, FsCardReviewReportStore, FsCardRolloutStore, SqliteAgentRunHistory,
    SqliteLabelGroupRepository,
};
use infrastructure::sprints::FileSprintRepository;
use std::sync::Arc;

/// Board, cards, their runs, and sprints.
pub(super) struct BoardPorts {
    pub(super) boards: Arc<dyn BoardRepository>,
    pub(super) label_groups: Arc<dyn LabelGroupRepository>,
    pub(super) card_spec_scaffolder: Arc<dyn CardSpecScaffolder>,
    pub(super) card_artifacts: Arc<dyn CardArtifactStore>,
    pub(super) card_review_reports: Arc<dyn CardReviewReportStore>,
    pub(super) card_review_checks: Arc<dyn CardReviewChecksRunner>,
    pub(super) card_review_git_diff: Arc<dyn CardReviewGitDiff>,
    pub(super) card_rollouts: Arc<dyn CardRolloutStore>,
    pub(super) agent_run_executor: Arc<dyn AgentRunExecutor>,
    pub(super) agent_run_history: Arc<dyn AgentRunHistory>,
    pub(super) sprints: Arc<dyn SprintRepository>,
}

impl BoardPorts {
    /// Draws from many contexts, one argument for each.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn wire(
        base: &Foundation,
        agents: &AgentPorts,
        project: &ProjectPorts,
        flow: &FlowPorts,
        vault: &VaultPorts,
        records: &RecordsPorts,
        settings: &SettingsPorts,
        doubles: &TestDoubles,
    ) -> Self {
        let boards: Arc<dyn BoardRepository> = Arc::new(FileBoardRepository::new(
            Arc::clone(&project.projects),
            base.config_dir.join("locks"),
        ));
        let card_spec_scaffolder: Arc<dyn CardSpecScaffolder> =
            Arc::new(FileCardSpecScaffolder::new(Arc::clone(&project.projects)));
        let card_artifacts: Arc<dyn CardArtifactStore> =
            Arc::new(FsCardArtifactStore::new(Arc::clone(&project.projects)));
        let card_review_reports: Arc<dyn CardReviewReportStore> =
            Arc::new(FsCardReviewReportStore::new(Arc::clone(&card_artifacts)));
        let card_review_checks: Arc<dyn CardReviewChecksRunner> =
            doubles.review_checks.clone().unwrap_or_else(|| Arc::new(CliCardReviewChecksRunner));
        let card_review_git_diff: Arc<dyn CardReviewGitDiff> = Arc::new(CliCardReviewGitDiff);
        let card_rollouts: Arc<dyn CardRolloutStore> =
            Arc::new(FsCardRolloutStore::new(Arc::clone(&card_artifacts)));
        let sprints: Arc<dyn SprintRepository> = Arc::new(FileSprintRepository::new(
            Arc::clone(&project.projects),
            base.config_dir.clone(),
        ));
        let label_groups: Arc<dyn LabelGroupRepository> =
            Arc::new(SqliteLabelGroupRepository::new(base.database.clone()));
        let agent_run_outcome_applier: Arc<dyn AgentRunOutcomeApplier> =
            Arc::new(DefaultAgentRunOutcomeApplier::new(
                Arc::clone(&boards),
                Arc::clone(&card_artifacts),
                Arc::clone(&flow.agent_questions),
                Arc::clone(&records.journal_entries),
                Arc::clone(&settings.usage_privacy),
                Arc::clone(&vault.vault_secret_redaction),
                Arc::clone(&base.clock),
            ));
        let agent_commands = doubles.agent_commands.clone().unwrap_or_else(|| {
            let run_files = base.config_dir.join("runs");
            Arc::new(InstalledAgentCommands::new(Arc::clone(&agents.agents), run_files))
        });
        let agent_run_history: Arc<dyn AgentRunHistory> =
            Arc::new(SqliteAgentRunHistory::new(base.database.clone()));
        let agent_run_executor = doubles.agent_run_executor.clone().unwrap_or_else(|| {
            Arc::new(CliAgentRunExecutor::new(
                Arc::clone(&base.clock),
                agent_commands,
                AgentRunResults {
                    registry: Arc::clone(&agents.agent_run_registry),
                    history: Arc::clone(&agent_run_history),
                    outcome_applier: agent_run_outcome_applier,
                },
                Arc::clone(&settings.usage_privacy),
                Arc::clone(&vault.vault_secret_redaction),
            ))
        });
        Self {
            boards,
            label_groups,
            card_spec_scaffolder,
            card_artifacts,
            card_review_reports,
            card_review_checks,
            card_review_git_diff,
            card_rollouts,
            agent_run_executor,
            agent_run_history,
            sprints,
        }
    }
}

impl Runtime {
    /// Board repository port.
    #[must_use]
    pub fn boards(&self) -> &dyn BoardRepository {
        self.board.boards.as_ref()
    }

    /// Delivery label taxonomy repository.
    #[must_use]
    pub fn label_groups(&self) -> &dyn LabelGroupRepository {
        self.board.label_groups.as_ref()
    }

    /// Shared board repository handle for parallel hub assembly.
    #[must_use]
    pub fn boards_arc(&self) -> Arc<dyn BoardRepository> {
        Arc::clone(&self.board.boards)
    }

    /// Card spec scaffolding port.
    #[must_use]
    pub fn card_spec_scaffolder(&self) -> &dyn CardSpecScaffolder {
        self.board.card_spec_scaffolder.as_ref()
    }

    /// Card artifact read/write port.
    #[must_use]
    pub fn card_artifacts(&self) -> &dyn CardArtifactStore {
        self.board.card_artifacts.as_ref()
    }

    /// Guided review report persistence.
    #[must_use]
    pub fn card_review_reports(&self) -> &dyn CardReviewReportStore {
        self.board.card_review_reports.as_ref()
    }

    /// Guided review checks runner.
    #[must_use]
    pub fn card_review_checks(&self) -> &dyn CardReviewChecksRunner {
        self.board.card_review_checks.as_ref()
    }

    /// Guided review git diff collector.
    #[must_use]
    pub fn card_review_git_diff(&self) -> &dyn CardReviewGitDiff {
        self.board.card_review_git_diff.as_ref()
    }

    /// Card rollout persistence (`rollout.json`, release artifacts).
    #[must_use]
    pub fn card_rollouts(&self) -> &dyn CardRolloutStore {
        self.board.card_rollouts.as_ref()
    }

    /// Agent run executor port.
    #[must_use]
    pub fn agent_run_executor(&self) -> &dyn AgentRunExecutor {
        self.board.agent_run_executor.as_ref()
    }

    /// Agent runs that ended.
    #[must_use]
    pub fn agent_run_history(&self) -> &dyn AgentRunHistory {
        self.board.agent_run_history.as_ref()
    }

    /// Sprint repository port.
    #[must_use]
    pub fn sprints(&self) -> &dyn SprintRepository {
        self.board.sprints.as_ref()
    }

    /// Gate evaluation handler wired with flow dependencies.
    #[must_use]
    pub fn evaluate_card_gates_handler(&self) -> EvaluateCardGatesHandler<'_> {
        EvaluateCardGatesHandler::new(
            self.projects(),
            self.boards(),
            self.approvals(),
            self.agent_questions(),
            self.worktrees(),
            self.worktree_git(),
            self.canonical_rules(),
        )
    }

    /// Reader of what is going on around the cards.
    #[must_use]
    pub fn card_situations(&self) -> CardSituationReader<'_> {
        CardSituationReader {
            artifacts: self.card_artifacts(),
            reports: self.card_review_reports(),
            rollouts: self.card_rollouts(),
            runs: self.agent_run_registry(),
            approvals: self.approvals(),
            questions: self.agent_questions(),
        }
    }
}

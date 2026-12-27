//! Board, cards, their runs, and sprints.

use super::Runtime;
use super::foundation::Foundation;
use super::project::ProjectPorts;
use super::test_doubles::TestDoubles;
use application::automations::use_cases::DispatchAutomationEventHandler;
use application::board::CardStageChange;
use application::board::ports::{
    BoardRepository, CardArtifactStore, CardReviewChecksRunner, CardReviewGitDiff,
    CardReviewReportStore, CardRolloutStore, CardSpecScaffolder, LabelGroupRepository,
};
use application::board::situation::CardSituationReader;
use application::flow::use_cases::evaluate_card_gates::EvaluateCardGatesHandler;
use application::journal::use_cases::record_journal_entry::JournalWriteDeps;
use application::sprints::ports::SprintRepository;
use application::stage_hook::use_cases::ExecuteStageHooksHandler;
use application::worktree::use_cases::materialize_card_worktree::MaterializeCardWorktreeHandler;
use infrastructure::board::{
    CliCardReviewChecksRunner, CliCardReviewGitDiff, FileBoardRepository, FileCardSpecScaffolder,
    FsCardArtifactStore, FsCardReviewReportStore, FsCardRolloutStore, SharedLabelGroupRepository,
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
    pub(super) sprints: Arc<dyn SprintRepository>,
}

impl BoardPorts {
    pub(super) fn wire(base: &Foundation, project: &ProjectPorts, doubles: &TestDoubles) -> Self {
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
            Arc::new(SharedLabelGroupRepository::new(base.database.clone(), project.files.clone()));
        Self {
            boards,
            label_groups,
            card_spec_scaffolder,
            card_artifacts,
            card_review_reports,
            card_review_checks,
            card_review_git_diff,
            card_rollouts,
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

    /// What happens around a change of stage.
    #[must_use]
    pub fn card_stage_change(&self) -> CardStageChange<'_> {
        CardStageChange {
            hooks: ExecuteStageHooksHandler::new(
                self.stage_hooks(),
                self.stage_hook_executions(),
                self.stage_hook_runner(),
                JournalWriteDeps::new(
                    self.journal_entries(),
                    self.usage_privacy_settings(),
                    self.vault_secret_redaction(),
                ),
                self.projects(),
                self.worktrees(),
                self.clock(),
            ),
            worktrees: MaterializeCardWorktreeHandler::new(
                self.projects(),
                self.worktree_specs(),
                self.worktrees(),
                self.worktree_git(),
                self.worktree_git_sync(),
            ),
            automations: DispatchAutomationEventHandler::new(
                self.event_triggers(),
                self.execute_automation_action_handler(),
            ),
        }
    }

    /// Reader of what is going on around the cards.
    #[must_use]
    pub fn card_situations(&self) -> CardSituationReader<'_> {
        CardSituationReader {
            artifacts: self.card_artifacts(),
            reports: self.card_review_reports(),
            rollouts: self.card_rollouts(),
            runs: self.agent_run_registry(),
            history: self.agent_run_history(),
            approvals: self.approvals(),
            questions: self.agent_questions(),
        }
    }
}

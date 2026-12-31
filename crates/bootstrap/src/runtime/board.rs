//! Board, cards, their runs, and sprints.

use super::Runtime;
use super::foundation::Foundation;
use super::project::ProjectPorts;
use super::test_doubles::TestDoubles;
use application::agent_profile::use_cases::ResolveStageExecutionHandler;
use application::automations::use_cases::DispatchAutomationEventHandler;
use application::board::CardStageChange;
use application::board::ports::{
    BoardRepository, CardArtifactStore, CardFollowUps, CardReviewChecksRunner, CardReviewGitDiff,
    CardReviewNotes, CardReviewReportStore, CardRolloutStore, LabelGroupRepository,
    SpecChecksStore, TaskLine,
};
use application::board::situation::CardSituationReader;
use application::board::use_cases::add_card_review_note::AddCardReviewNoteHandler;
use application::board::use_cases::build_card_run_prompt::BuildCardRunPromptHandler;
use application::board::use_cases::list_card_follow_ups::ListCardFollowUpsHandler;
use application::board::use_cases::list_card_review_notes::ListCardReviewNotesHandler;
use application::board::use_cases::queue_card_follow_up::QueueCardFollowUpHandler;
use application::board::use_cases::remove_card_follow_up::RemoveCardFollowUpHandler;
use application::board::use_cases::resolve_card_review_note::ResolveCardReviewNoteHandler;
use application::board::use_cases::rewrite_card_follow_up::RewriteCardFollowUpHandler;
use application::board::use_cases::send_card_follow_up::SendCardFollowUpHandler;
use application::board::use_cases::start_card_run::StartCardRunHandler;
use application::flow::use_cases::evaluate_card_gates::EvaluateCardGatesHandler;
use application::journal::use_cases::record_journal_entry::JournalWriteDeps;
use application::sprints::ports::SprintRepository;
use application::stage_hook::use_cases::ExecuteStageHooksHandler;
use application::worktree::use_cases::materialize_card_worktree::MaterializeCardWorktreeHandler;
use infrastructure::board::{
    CliCardReviewChecksRunner, CliCardReviewGitDiff, FileBoardRepository, FsCardArtifactStore,
    FsCardReviewReportStore, FsCardRolloutStore, FsSpecChecksStore, InMemoryTaskLine,
    SharedLabelGroupRepository, SqliteCardFollowUps, SqliteCardReviewNotes,
};
use infrastructure::sprints::FileSprintRepository;
use std::sync::Arc;

/// Board, cards, their runs, and sprints.
pub(super) struct BoardPorts {
    pub(super) boards: Arc<dyn BoardRepository>,
    pub(super) label_groups: Arc<dyn LabelGroupRepository>,
    pub(super) card_artifacts: Arc<dyn CardArtifactStore>,
    pub(super) card_review_reports: Arc<dyn CardReviewReportStore>,
    pub(super) spec_checks: Arc<dyn SpecChecksStore>,
    pub(super) card_review_checks: Arc<dyn CardReviewChecksRunner>,
    pub(super) card_review_git_diff: Arc<dyn CardReviewGitDiff>,
    pub(super) card_rollouts: Arc<dyn CardRolloutStore>,
    pub(super) sprints: Arc<dyn SprintRepository>,
    pub(super) task_line: Arc<dyn TaskLine>,
    pub(super) card_follow_ups: Arc<dyn CardFollowUps>,
    pub(super) card_review_notes: Arc<dyn CardReviewNotes>,
}

impl BoardPorts {
    pub(super) fn wire(base: &Foundation, project: &ProjectPorts, doubles: &TestDoubles) -> Self {
        let boards: Arc<dyn BoardRepository> = Arc::new(FileBoardRepository::new(
            Arc::clone(&project.projects),
            base.config_dir.join("locks"),
        ));
        let card_artifacts: Arc<dyn CardArtifactStore> =
            Arc::new(FsCardArtifactStore::new(Arc::clone(&project.projects)));
        let card_review_reports: Arc<dyn CardReviewReportStore> =
            Arc::new(FsCardReviewReportStore::new(Arc::clone(&card_artifacts)));
        let spec_checks: Arc<dyn SpecChecksStore> =
            Arc::new(FsSpecChecksStore::new(Arc::clone(&card_artifacts)));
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
            card_artifacts,
            card_review_reports,
            spec_checks,
            card_review_checks,
            card_review_git_diff,
            card_rollouts,
            sprints,
            task_line: Arc::new(InMemoryTaskLine::default()),
            card_follow_ups: Arc::new(SqliteCardFollowUps::new(base.database.clone())),
            card_review_notes: Arc::new(SqliteCardReviewNotes::new(base.database.clone())),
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

    /// What the checks of the cards found.
    #[must_use]
    pub fn spec_checks(&self) -> &dyn SpecChecksStore {
        self.board.spec_checks.as_ref()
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
            asks: self.ask_remove_card_worktree(),
            automations: DispatchAutomationEventHandler::new(
                self.event_triggers(),
                self.execute_automation_action_handler(),
            ),
        }
    }

    /// Decides which agent does a stage, and what it may do.
    #[must_use]
    pub fn stage_execution(&self) -> ResolveStageExecutionHandler<'_> {
        ResolveStageExecutionHandler::new(
            self.stage_agent_reader(),
            self.provider_model_catalog(),
            self.connect_mcp_servers(),
            self.skill_reader(),
        )
    }

    /// Follow-ups that wait for the agent of a card.
    #[must_use]
    pub fn card_follow_ups(&self) -> &dyn CardFollowUps {
        self.board.card_follow_ups.as_ref()
    }

    /// Lists the follow-ups of a card.
    #[must_use]
    pub fn list_card_follow_ups(&self) -> ListCardFollowUpsHandler<'_> {
        ListCardFollowUpsHandler::new(self.card_follow_ups())
    }

    /// Puts a follow-up on the queue of a card.
    #[must_use]
    pub fn queue_card_follow_up(&self) -> QueueCardFollowUpHandler<'_> {
        QueueCardFollowUpHandler::new(self.card_follow_ups(), self.clock())
    }

    /// Changes the words of a follow-up.
    #[must_use]
    pub fn rewrite_card_follow_up(&self) -> RewriteCardFollowUpHandler<'_> {
        RewriteCardFollowUpHandler::new(self.card_follow_ups())
    }

    /// Takes a follow-up out of the queue.
    #[must_use]
    pub fn remove_card_follow_up(&self) -> RemoveCardFollowUpHandler<'_> {
        RemoveCardFollowUpHandler::new(self.card_follow_ups())
    }

    /// Inline review notes of a card.
    #[must_use]
    pub fn card_review_notes(&self) -> &dyn CardReviewNotes {
        self.board.card_review_notes.as_ref()
    }

    /// Lists the inline review notes of a card.
    #[must_use]
    pub fn list_card_review_notes(&self) -> ListCardReviewNotesHandler<'_> {
        ListCardReviewNotesHandler::new(self.card_review_notes())
    }

    /// Keeps an inline review note and queues it for the agent.
    #[must_use]
    pub fn add_card_review_note(&self) -> AddCardReviewNoteHandler<'_> {
        AddCardReviewNoteHandler::new(
            self.card_review_notes(),
            self.card_follow_ups(),
            self.clock(),
        )
    }

    /// Marks an inline review note resolved.
    #[must_use]
    pub fn resolve_card_review_note(&self) -> ResolveCardReviewNoteHandler<'_> {
        ResolveCardReviewNoteHandler::new(self.card_review_notes())
    }

    /// Sends the next follow-up when the agent of the card is idle.
    #[must_use]
    pub fn send_card_follow_up(&self) -> SendCardFollowUpHandler<'_> {
        SendCardFollowUpHandler::new(
            self.card_follow_ups(),
            self.agent_run_registry(),
            self.start_card_run(),
        )
    }

    /// Starts agents for the cards.
    #[must_use]
    pub fn start_card_run(&self) -> StartCardRunHandler<'_> {
        StartCardRunHandler {
            projects: self.projects(),
            boards: self.boards(),
            prompts: BuildCardRunPromptHandler {
                boards: self.boards(),
                artifacts: self.card_artifacts(),
                specs: self.spec_kit_store(),
                questions: self.agent_questions(),
                card_issues: self.card_issues(),
                worktree_specs: self.worktree_specs(),
            },
            executor: self.agent_run_executor(),
            runs: self.agent_run_registry(),
            execution: self.stage_execution(),
            folders: self.card_folders(),
            recall: self.recall(),
            line: self.board.task_line.as_ref(),
            learning: self.learning(),
        }
    }

    /// Reader of what is going on around the cards.
    #[must_use]
    pub fn card_situations(&self) -> CardSituationReader<'_> {
        CardSituationReader {
            artifacts: self.card_artifacts(),
            reports: self.card_review_reports(),
            checks: self.spec_checks(),
            rollouts: self.card_rollouts(),
            runs: self.agent_run_registry(),
            history: self.agent_run_history(),
            approvals: self.approvals(),
            questions: self.agent_questions(),
            specs: self.worktree_specs(),
            host: self.project_host(),
            merge_requests: self.merge_request_host(),
        }
    }
}

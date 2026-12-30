//! Work of agent CLIs, for cards and for conversations.

use super::Runtime;
use super::agents::AgentPorts;
use super::board::BoardPorts;
use super::flow::FlowPorts;
use super::foundation::Foundation;
use super::knowledge::KnowledgePorts;
use super::project::ProjectPorts;
use super::records::RecordsPorts;
use super::session::SessionPorts;
use super::settings::SettingsPorts;
use super::system::SystemPorts;
use super::test_doubles::TestDoubles;
use super::vault::VaultPorts;
use application::agent_run::HeldAgentRunExecutor;
use application::agent_run::ports::{
    AgentRunEnds, AgentRunExecutor, AgentRunHistory, CopyPreparation, PlanReminderRepository,
};
use application::project_action::services::ActionCopyPreparation;
use infrastructure::agent_run::{
    AgentRunEndsChannel, AgentRunMounts, AgentRunResults, CliAgentRunExecutor, OwnerOutcomeApplier,
    SqliteAgentRunHistory, SqlitePlanReminderRepository,
};

use super::activity::ActivityPorts;
use infrastructure::agent_session::{ConversationRunOutcomeApplier, MergeOutcomeApplier};
use infrastructure::board::CardRunOutcomeApplier;
use infrastructure::knowledge::LearningOutcomeApplier;
use infrastructure::worktree::GitNewCopies;
use std::sync::Arc;

/// Work of agent CLIs, for cards and for conversations.
pub(super) struct AgentRunPorts {
    pub(super) executor: Arc<dyn AgentRunExecutor>,
    pub(super) history: Arc<dyn AgentRunHistory>,
    pub(super) ends: Arc<dyn AgentRunEnds>,
    pub(super) reminders: Arc<dyn PlanReminderRepository>,
}

impl AgentRunPorts {
    /// Draws from many contexts, one argument for each.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn wire(
        base: &Foundation,
        agents: &AgentPorts,
        project: &ProjectPorts,
        board: &BoardPorts,
        session: &SessionPorts,
        flow: &FlowPorts,
        vault: &VaultPorts,
        records: &RecordsPorts,
        settings: &SettingsPorts,
        knowledge: &KnowledgePorts,
        system: &SystemPorts,
        activity: &ActivityPorts,
        doubles: &TestDoubles,
    ) -> Self {
        let history: Arc<dyn AgentRunHistory> =
            Arc::new(SqliteAgentRunHistory::new(base.database.clone()));
        let ends: Arc<dyn AgentRunEnds> = Arc::new(AgentRunEndsChannel::default());
        let executor = doubles.agent_run_executor.clone().unwrap_or_else(|| {
            let commands = agents.commands(base, doubles);
            let outcomes = OwnerOutcomeApplier {
                cards: Arc::new(CardRunOutcomeApplier {
                    boards: Arc::clone(&board.boards),
                    artifacts: Arc::clone(&board.card_artifacts),
                    reports: Arc::clone(&board.card_review_reports),
                    checks: Arc::clone(&board.spec_checks),
                    questions: Arc::clone(&flow.agent_questions),
                    journal: Arc::clone(&records.journal_entries),
                    usage_privacy: Arc::clone(&settings.usage_privacy),
                    vault_redaction: Arc::clone(&vault.vault_secret_redaction),
                    clock: Arc::clone(&base.clock),
                }),
                conversations: Arc::new(MergeOutcomeApplier {
                    inner: Arc::new(ConversationRunOutcomeApplier::new(
                        Arc::clone(&session.agent_sessions),
                        Arc::clone(&base.clock),
                    )),
                    projects: Arc::clone(&project.projects),
                    sessions: Arc::clone(&session.agent_sessions),
                    works: Arc::clone(&session.merge_works),
                }),
            };
            let outcomes = LearningOutcomeApplier {
                inner: Arc::new(outcomes),
                sessions: Arc::clone(&session.agent_sessions),
                memories: Arc::clone(&knowledge.memories),
                proposals: Arc::clone(&knowledge.memory_proposals),
                choices: Arc::clone(&knowledge.memory_choices),
                clock: Arc::clone(&base.clock),
            };
            let preparation: Arc<dyn CopyPreparation> = Arc::new(ActionCopyPreparation::new(
                Arc::clone(&project.actions),
                Arc::new(GitNewCopies),
            ));
            Arc::new(
                CliAgentRunExecutor::new(
                    Arc::clone(&base.clock),
                    commands,
                    AgentRunResults {
                        registry: Arc::clone(&agents.agent_run_registry),
                        history: Arc::clone(&history),
                        outcome_applier: Arc::new(outcomes),
                        ends: Arc::clone(&ends),
                    },
                    preparation,
                    Arc::clone(&settings.usage_privacy),
                    Arc::clone(&vault.vault_secret_redaction),
                )
                .with_mounts(AgentRunMounts {
                    projects: Arc::clone(&project.projects),
                    additional_roots: Arc::clone(&project.additional_roots),
                    activity: Arc::clone(&activity.sink)
                        as Arc<dyn application::activity::ports::ActivitySink>,
                }),
            )
        });
        let executor = Arc::new(HeldAgentRunExecutor::new(executor, Arc::clone(&system.closing)));
        let reminders = Arc::new(SqlitePlanReminderRepository::new(base.database.clone()));
        Self { executor, history, ends, reminders }
    }
}

impl Runtime {
    /// Starts agent CLIs and talks with them.
    #[must_use]
    pub fn agent_run_executor(&self) -> &dyn AgentRunExecutor {
        self.agent_runs.executor.as_ref()
    }

    /// Says when agents end.
    #[must_use]
    pub fn agent_run_ends(&self) -> &dyn AgentRunEnds {
        self.agent_runs.ends.as_ref()
    }

    /// Plans that a person waits for.
    #[must_use]
    pub fn plan_reminders(&self) -> &dyn PlanReminderRepository {
        self.agent_runs.reminders.as_ref()
    }

    /// Runs that ended.
    #[must_use]
    pub fn agent_run_history(&self) -> &dyn AgentRunHistory {
        self.agent_runs.history.as_ref()
    }
}

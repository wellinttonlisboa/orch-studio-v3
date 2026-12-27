//! Board outbound ports.

mod agent_run_executor;
mod agent_run_history;
mod agent_run_outcome;
mod agent_run_registry;
mod board_edit;
mod board_repository;
mod card_artifact_store;
mod card_review_checks_runner;
mod card_review_git_diff;
mod card_review_report_store;
mod card_rollout_store;
mod card_spec_scaffolder;
mod label_group_repository;

pub use agent_run_executor::{AgentRunExecutor, AgentRunSubscription};
pub use agent_run_history::AgentRunHistory;
pub use agent_run_outcome::{AgentRunOutcome, AgentRunOutcomeApplier};
pub use agent_run_registry::AgentRunRegistry;
pub use board_edit::BoardEdit;
pub use board_repository::BoardRepository;
pub use card_artifact_store::CardArtifactStore;
pub use card_review_checks_runner::CardReviewChecksRunner;
pub use card_review_git_diff::CardReviewGitDiff;
pub use card_review_report_store::CardReviewReportStore;
pub use card_rollout_store::CardRolloutStore;
pub use card_spec_scaffolder::CardSpecScaffolder;
pub use label_group_repository::LabelGroupRepository;

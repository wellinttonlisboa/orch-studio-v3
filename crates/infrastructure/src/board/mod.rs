//! Board outbound adapters.

pub(crate) mod agent_run_response;
mod card_review_markdown;
mod card_rollout_markdown;
mod cli_agent_run_executor;
mod cli_card_review_checks_runner;
mod cli_card_review_git_diff;
mod default_agent_run_outcome_applier;
mod file_card_spec_scaffolder;
mod fs_card_artifact_store;
mod fs_card_review_report_store;
mod fs_card_rollout_store;
mod in_memory_agent_run_registry;
mod live_agent_runs;
pub mod persistence;
mod review_report_file_schema;
mod rollout_file_schema;
mod run_voice;
mod sqlite_agent_run_history;
mod sqlite_label_group_repository;
mod stored_agent_run;
pub mod utf8_truncate_limit;

pub use cli_agent_run_executor::{AgentRunResults, CliAgentRunExecutor};
pub use cli_card_review_checks_runner::CliCardReviewChecksRunner;
pub use cli_card_review_git_diff::CliCardReviewGitDiff;
pub use default_agent_run_outcome_applier::DefaultAgentRunOutcomeApplier;
pub use file_card_spec_scaffolder::FileCardSpecScaffolder;
pub use fs_card_artifact_store::FsCardArtifactStore;
pub use fs_card_review_report_store::FsCardReviewReportStore;
pub use fs_card_rollout_store::FsCardRolloutStore;
pub use in_memory_agent_run_registry::InMemoryAgentRunRegistry;
pub use persistence::FileBoardRepository;
pub use sqlite_agent_run_history::SqliteAgentRunHistory;
pub use sqlite_label_group_repository::SqliteLabelGroupRepository;

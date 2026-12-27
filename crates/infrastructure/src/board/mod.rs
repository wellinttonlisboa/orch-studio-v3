//! Board outbound adapters.

pub(crate) mod agent_run_response;
mod card_review_markdown;
mod card_rollout_markdown;
mod card_run_outcome_applier;
mod cli_card_review_checks_runner;
mod cli_card_review_git_diff;
mod file_card_spec_scaffolder;
mod fs_card_artifact_store;
mod fs_card_review_report_store;
mod fs_card_rollout_store;
pub mod persistence;
mod review_commands;
mod review_report_file_schema;
mod rollout_file_schema;
mod shared_label_group_repository;
pub mod utf8_truncate_limit;

pub use card_run_outcome_applier::CardRunOutcomeApplier;
pub use cli_card_review_checks_runner::CliCardReviewChecksRunner;
pub use cli_card_review_git_diff::CliCardReviewGitDiff;
pub use file_card_spec_scaffolder::FileCardSpecScaffolder;
pub use fs_card_artifact_store::FsCardArtifactStore;
pub use fs_card_review_report_store::FsCardReviewReportStore;
pub use fs_card_rollout_store::FsCardRolloutStore;
pub use persistence::FileBoardRepository;
pub use shared_label_group_repository::{LABELS_FILE, SharedLabelGroupRepository};

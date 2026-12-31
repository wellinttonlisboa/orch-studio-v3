//! Board outbound adapters.

pub(crate) mod agent_run_response;
mod card_review_markdown;
mod card_rollout_markdown;
mod card_run_outcome_applier;
mod cli_card_review_checks_runner;
mod cli_card_review_git_diff;
mod fs_card_artifact_store;
mod fs_card_review_report_store;
mod fs_card_rollout_store;
mod fs_spec_checks_store;
mod in_memory_task_line;
pub mod persistence;
mod review_commands;
mod review_report_file_schema;
mod rollout_file_schema;
mod shared_label_group_repository;
mod spec_checks_file_schema;
mod sqlite_card_follow_ups;
mod sqlite_card_review_notes;
pub mod utf8_truncate_limit;

pub use card_run_outcome_applier::CardRunOutcomeApplier;
pub use cli_card_review_checks_runner::CliCardReviewChecksRunner;
pub use cli_card_review_git_diff::CliCardReviewGitDiff;
pub use fs_card_artifact_store::FsCardArtifactStore;
pub use fs_card_review_report_store::FsCardReviewReportStore;
pub use fs_card_rollout_store::FsCardRolloutStore;
pub use fs_spec_checks_store::FsSpecChecksStore;
pub use in_memory_task_line::InMemoryTaskLine;
pub use persistence::FileBoardRepository;
pub use shared_label_group_repository::{LABELS_FILE, SharedLabelGroupRepository};
pub use sqlite_card_follow_ups::SqliteCardFollowUps;
pub use sqlite_card_review_notes::SqliteCardReviewNotes;

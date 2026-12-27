//! Issue adapters.

mod file_issue_source_repository;
mod plain_text;
mod redmine;
mod shared_card_issue_repository;

pub use file_issue_source_repository::FileIssueSourceRepository;
pub use redmine::RedmineTracker;
pub use shared_card_issue_repository::SharedCardIssueRepository;

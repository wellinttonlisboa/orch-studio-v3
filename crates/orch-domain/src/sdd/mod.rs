//! Spec-driven development (`github/spec-kit`) domain model.

mod error;
mod parse_tasks_md;
mod run_spec_analyze_gate;
mod spec_analyze_finding;
mod spec_analyze_report;
mod spec_artifact_entry;
mod spec_artifact_path;
mod tasks_md_checkbox;
mod tasks_md_summary;
mod tasks_md_task_item;
mod toggle_tasks_md_checkbox;

pub use error::SddError;
pub use parse_tasks_md::parse_tasks_md;
pub use run_spec_analyze_gate::{count_unresolved_clarifications, run_spec_analyze_gate};
pub use spec_analyze_finding::{SpecAnalyzeFinding, SpecAnalyzeSeverity};
pub use spec_analyze_report::SpecAnalyzeReport;
pub use spec_artifact_entry::SpecArtifactEntry;
pub use spec_artifact_path::SpecArtifactPath;
pub use tasks_md_summary::TasksMdSummary;
pub use tasks_md_task_item::TasksMdTaskItem;
pub use toggle_tasks_md_checkbox::toggle_tasks_md_checkbox;

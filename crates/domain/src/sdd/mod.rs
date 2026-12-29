//! Spec-driven development (`github/spec-kit`) domain model.

mod appended_tasks;
mod checklist;
mod compose_task_prompts;
mod error;
mod markdown_section;
mod next_task_group;
mod parse_tasks_md;
mod run_spec_analyze_gate;
mod spec_analyze_finding;
mod spec_analyze_report;
mod spec_artifact_entry;
mod spec_artifact_path;
mod spec_check;
mod spec_check_report;
mod spec_checks;
mod task_prompt;
mod task_prompt_part;
mod tasks_md_checkbox;
mod tasks_md_summary;
mod tasks_md_task_item;
mod toggle_tasks_md_checkbox;

pub use appended_tasks::appended_tasks;
pub use checklist::{
    CHECKLIST_PATH, ChecklistItem, parse_checklist, renewed_checklist, tick_checklist,
};
pub use compose_task_prompts::{TaskPromptDocuments, compose_task_prompts};
pub use error::SddError;
pub use next_task_group::next_task_group;
pub use parse_tasks_md::parse_tasks_md;
pub use run_spec_analyze_gate::{count_unresolved_clarifications, run_spec_analyze_gate};
pub use spec_analyze_finding::{SpecAnalyzeFinding, SpecAnalyzeSeverity};
pub use spec_analyze_report::SpecAnalyzeReport;
pub use spec_artifact_entry::SpecArtifactEntry;
pub use spec_artifact_path::SpecArtifactPath;
pub use spec_check::SpecCheck;
pub use spec_check_report::{SpecCheckItem, SpecCheckLevel, SpecCheckReport};
pub use spec_checks::SpecChecks;
pub use task_prompt::{TaskPrompt, guidance_path_of};
pub use task_prompt_part::{TaskPromptPart, TaskPromptPartKind};
pub use tasks_md_summary::TasksMdSummary;
pub use tasks_md_task_item::TasksMdTaskItem;
pub use toggle_tasks_md_checkbox::toggle_tasks_md_checkbox;

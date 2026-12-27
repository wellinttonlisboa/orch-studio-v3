//! Spec-driven development API DTOs.

mod spec_analyze_finding_dto;
mod spec_analyze_report_dto;
mod spec_artifact_body_dto;
mod spec_artifact_entry_dto;
mod tasks_md_summary_dto;
mod toggle_spec_task_body;
mod toggle_spec_task_response_dto;

pub use spec_analyze_finding_dto::SpecAnalyzeFindingDto;
pub use spec_analyze_report_dto::SpecAnalyzeReportDto;
pub use spec_artifact_body_dto::SpecArtifactBodyDto;
pub use spec_artifact_entry_dto::SpecArtifactEntryDto;
pub use tasks_md_summary_dto::TasksMdSummaryDto;
pub use toggle_spec_task_body::ToggleSpecTaskBody;
pub use toggle_spec_task_response_dto::ToggleSpecTaskResponseDto;

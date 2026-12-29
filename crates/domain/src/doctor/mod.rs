//! Doctor bounded context — environment and project diagnostics.

mod check_category;
mod check_id;
mod check_remedy;
mod check_severity;
mod doctor_check;
mod doctor_report;
mod error;
mod health_status;
mod project_doctor_summary;

pub use check_category::CheckCategory;
pub use check_id::CheckId;
pub use check_remedy::CheckRemedy;
pub use check_severity::CheckSeverity;
pub use doctor_check::DoctorCheck;
pub use doctor_report::DoctorReport;
pub use error::DoctorError;
pub use health_status::HealthStatus;
pub use project_doctor_summary::{ProjectDoctorLevel, ProjectDoctorSummary};

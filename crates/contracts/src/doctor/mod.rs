//! Doctor transport contracts.

mod check_category_dto;
mod check_remedy_dto;
mod check_severity_dto;
mod doctor_check_dto;
mod doctor_report_dto;
mod health_status_dto;
mod repair_project_body;

pub use check_category_dto::CheckCategoryDto;
pub use check_remedy_dto::CheckRemedyDto;
pub use check_severity_dto::CheckSeverityDto;
pub use doctor_check_dto::DoctorCheckDto;
pub use doctor_report_dto::DoctorReportDto;
pub use health_status_dto::DoctorHealthStatusDto;
pub use repair_project_body::RepairProjectBody;

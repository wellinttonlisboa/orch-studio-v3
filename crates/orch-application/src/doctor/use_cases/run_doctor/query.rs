//! [`RunDoctorQuery`].

/// Requests a global or project-scoped doctor run.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RunDoctorQuery {
    /// When set, run project-scoped checks for this registered id.
    pub project_id: Option<String>,
}

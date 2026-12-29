//! [`DoctorCheck`] single probe result.

use super::check_category::CheckCategory;
use super::check_id::CheckId;
use super::check_remedy::CheckRemedy;
use super::check_severity::CheckSeverity;

/// One diagnostic check outcome. The screen has the words for its id.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DoctorCheck {
    id: CheckId,
    category: CheckCategory,
    severity: CheckSeverity,
    detail: Option<String>,
    subtitle: Option<String>,
    remedy: Option<CheckRemedy>,
}

impl DoctorCheck {
    /// Constructs a check result.
    #[must_use]
    pub const fn new(id: CheckId, category: CheckCategory, severity: CheckSeverity) -> Self {
        Self { id, category, severity, detail: None, subtitle: None, remedy: None }
    }

    /// What was found, as a path, a branch, or a name.
    #[must_use]
    pub fn with_detail(self, detail: Option<String>) -> Self {
        Self { detail, ..self }
    }

    /// Secondary line (for example the path of a program).
    #[must_use]
    pub fn with_subtitle(self, subtitle: Option<String>) -> Self {
        Self { subtitle, ..self }
    }

    /// What solves it.
    #[must_use]
    pub fn with_remedy(self, remedy: CheckRemedy) -> Self {
        Self { remedy: Some(remedy), ..self }
    }

    /// Stable check slug.
    #[must_use]
    pub const fn id(&self) -> &CheckId {
        &self.id
    }

    /// Category grouping.
    #[must_use]
    pub const fn category(&self) -> CheckCategory {
        self.category
    }

    /// Severity outcome.
    #[must_use]
    pub const fn severity(&self) -> CheckSeverity {
        self.severity
    }

    /// What was found.
    #[must_use]
    pub fn detail(&self) -> Option<&str> {
        self.detail.as_deref()
    }

    /// Secondary line.
    #[must_use]
    pub fn subtitle(&self) -> Option<&str> {
        self.subtitle.as_deref()
    }

    /// What solves it, when something does.
    #[must_use]
    pub const fn remedy(&self) -> Option<CheckRemedy> {
        self.remedy
    }
}

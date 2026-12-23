//! [`DoctorCheck`] single probe result.

use super::check_category::CheckCategory;
use super::check_id::CheckId;
use super::check_severity::CheckSeverity;

/// One diagnostic check outcome.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DoctorCheck {
    id: CheckId,
    category: CheckCategory,
    severity: CheckSeverity,
    title_key: String,
    detail: Option<String>,
    subtitle: Option<String>,
    remediation_key: Option<String>,
}

impl DoctorCheck {
    /// Constructs a check result.
    #[must_use]
    pub fn new(
        id: CheckId,
        category: CheckCategory,
        severity: CheckSeverity,
        title_key: impl Into<String>,
        detail: Option<String>,
        subtitle: Option<String>,
        remediation_key: Option<String>,
    ) -> Self {
        Self {
            id,
            category,
            severity,
            title_key: title_key.into(),
            detail,
            subtitle,
            remediation_key,
        }
    }

    /// Stable check slug.
    #[must_use]
    pub fn id(&self) -> &CheckId {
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

    /// i18n key for the title.
    #[must_use]
    pub fn title_key(&self) -> &str {
        &self.title_key
    }

    /// Optional human detail.
    #[must_use]
    pub fn detail(&self) -> Option<&str> {
        self.detail.as_deref()
    }

    /// Optional secondary line (for example version or binary path).
    #[must_use]
    pub fn subtitle(&self) -> Option<&str> {
        self.subtitle.as_deref()
    }

    /// Optional i18n remediation hint key.
    #[must_use]
    pub fn remediation_key(&self) -> Option<&str> {
        self.remediation_key.as_deref()
    }
}

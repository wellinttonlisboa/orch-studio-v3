//! [`ReviewFinding`] — one actionable review issue.

use super::review_finding_severity::ReviewFindingSeverity;

/// Single structured finding from tests, scans, or human review.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReviewFinding {
    id: String,
    severity: ReviewFindingSeverity,
    message: String,
    file_path: Option<String>,
    line: Option<u32>,
    resolved: bool,
}

impl ReviewFinding {
    /// Creates a finding with a stable id.
    pub fn new(
        id: impl Into<String>,
        severity: ReviewFindingSeverity,
        message: impl Into<String>,
    ) -> Self {
        Self {
            id: id.into(),
            severity,
            message: message.into(),
            file_path: None,
            line: None,
            resolved: false,
        }
    }

    /// Attaches a source location.
    #[must_use]
    pub fn with_location(mut self, file_path: impl Into<String>, line: Option<u32>) -> Self {
        self.file_path = Some(file_path.into());
        self.line = line;
        self
    }

    /// Marks the finding resolved.
    #[must_use]
    pub fn mark_resolved(mut self) -> Self {
        self.resolved = true;
        self
    }

    /// Stable finding id.
    #[must_use]
    pub fn id(&self) -> &str {
        &self.id
    }

    /// Severity.
    #[must_use]
    pub const fn severity(&self) -> ReviewFindingSeverity {
        self.severity
    }

    /// Human-readable summary.
    #[must_use]
    pub fn message(&self) -> &str {
        &self.message
    }

    /// File path when known.
    #[must_use]
    pub fn file_path(&self) -> Option<&str> {
        self.file_path.as_deref()
    }

    /// 1-based line when known.
    #[must_use]
    pub const fn line(&self) -> Option<u32> {
        self.line
    }

    /// Whether the finding is closed.
    #[must_use]
    pub const fn is_resolved(&self) -> bool {
        self.resolved
    }

    /// Whether this finding blocks Gate 4 approval.
    #[must_use]
    pub const fn blocks_verdict(&self) -> bool {
        !self.resolved
            && matches!(
                self.severity,
                ReviewFindingSeverity::Blocker | ReviewFindingSeverity::Major
            )
    }
}

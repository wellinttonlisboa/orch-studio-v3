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
    explanation: String,
    suggestion: String,
    reference: String,
    resolved: bool,
    dismissal: Option<String>,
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
            explanation: String::new(),
            suggestion: String::new(),
            reference: String::new(),
            resolved: false,
            dismissal: None,
        }
    }

    /// Attaches a source location.
    #[must_use]
    pub fn with_location(mut self, file_path: impl Into<String>, line: Option<u32>) -> Self {
        self.file_path = Some(file_path.into());
        self.line = line;
        self
    }

    /// Tells why it matters, how to fix it, and what it is about: a requirement or an area.
    #[must_use]
    pub fn explained(
        mut self,
        explanation: impl Into<String>,
        suggestion: impl Into<String>,
        reference: impl Into<String>,
    ) -> Self {
        self.explanation = explanation.into();
        self.suggestion = suggestion.into();
        self.reference = reference.into();
        self
    }

    /// Leaves it out of the verdict for the reason a person gives, or brings it back.
    #[must_use]
    pub fn with_dismissal(mut self, reason: Option<String>) -> Self {
        self.dismissal = reason;
        self
    }

    /// Whether `other` tells the same thing about the same file.
    #[must_use]
    pub fn is_same_as(&self, other: &Self) -> bool {
        let words = |own: &Self| own.message.trim().to_lowercase();
        self.file_path == other.file_path && words(self) == words(other)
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

    /// Why it matters.
    #[must_use]
    pub fn explanation(&self) -> &str {
        &self.explanation
    }

    /// How to fix it.
    #[must_use]
    pub fn suggestion(&self) -> &str {
        &self.suggestion
    }

    /// Requirement or area it is about.
    #[must_use]
    pub fn reference(&self) -> &str {
        &self.reference
    }

    /// Why a person left it out.
    #[must_use]
    pub fn dismissal(&self) -> Option<&str> {
        self.dismissal.as_deref()
    }

    /// Whether the finding is closed, solved or left out.
    #[must_use]
    pub const fn is_resolved(&self) -> bool {
        self.resolved || self.dismissal.is_some()
    }

    /// Whether this finding keeps the card from being approved.
    #[must_use]
    pub const fn blocks_verdict(&self) -> bool {
        !self.is_resolved()
            && matches!(
                self.severity,
                ReviewFindingSeverity::Blocker | ReviewFindingSeverity::Major
            )
    }
}

//! [`RolloutValidationItem`] — homolog validation checklist row.

use super::validation_check_kind::ValidationCheckKind;
use super::validation_check_status::ValidationCheckStatus;

/// One homolog validation checklist entry.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RolloutValidationItem {
    id: String,
    kind: ValidationCheckKind,
    code: String,
    label: String,
    status: ValidationCheckStatus,
    evidence_note: String,
}

impl RolloutValidationItem {
    /// Creates a checklist row.
    #[must_use]
    pub fn new(
        id: impl Into<String>,
        kind: ValidationCheckKind,
        code: impl Into<String>,
        label: impl Into<String>,
    ) -> Self {
        Self {
            id: id.into(),
            kind,
            code: code.into(),
            label: label.into(),
            status: ValidationCheckStatus::Pending,
            evidence_note: String::new(),
        }
    }

    /// Row id for updates.
    #[must_use]
    pub fn id(&self) -> &str {
        &self.id
    }

    /// Check kind.
    #[must_use]
    pub const fn kind(&self) -> ValidationCheckKind {
        self.kind
    }

    /// Display code such as `CRITERION-1` or `REGRESSION`.
    #[must_use]
    pub fn code(&self) -> &str {
        &self.code
    }

    /// What the check is about, in the words of the spec or of a person. Empty for the checks that
    /// every card has, which the screen names by their kind.
    #[must_use]
    pub fn label(&self) -> &str {
        &self.label
    }

    /// How to call the check where only one name fits.
    #[must_use]
    pub fn name(&self) -> &str {
        if self.label.is_empty() { &self.code } else { &self.label }
    }

    /// Validation status.
    #[must_use]
    pub const fn status(&self) -> ValidationCheckStatus {
        self.status
    }

    /// Free-form evidence note.
    #[must_use]
    pub fn evidence_note(&self) -> &str {
        &self.evidence_note
    }

    /// Updates status and optional evidence note.
    pub fn apply_status(&mut self, status: ValidationCheckStatus, evidence_note: String) {
        self.status = status;
        self.evidence_note = evidence_note;
    }
}

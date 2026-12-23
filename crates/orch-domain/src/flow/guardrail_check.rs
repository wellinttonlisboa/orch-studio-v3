//! [`GuardrailCheck`] evaluated during gate runs.

use super::guardrail_check_id::GuardrailCheckId;
use super::guardrail_verdict::GuardrailVerdict;

/// One guardrail evaluation result.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GuardrailCheck {
    id: GuardrailCheckId,
    verdict: GuardrailVerdict,
    message_code: String,
    detail: Option<String>,
}

impl GuardrailCheck {
    /// Builds a check result.
    #[must_use]
    pub fn new(
        id: GuardrailCheckId,
        verdict: GuardrailVerdict,
        message_code: impl Into<String>,
        detail: Option<String>,
    ) -> Self {
        Self { id, verdict, message_code: message_code.into(), detail }
    }

    /// Stable check id.
    #[must_use]
    pub fn id(&self) -> &GuardrailCheckId {
        &self.id
    }

    /// Outcome severity.
    #[must_use]
    pub const fn verdict(&self) -> GuardrailVerdict {
        self.verdict
    }

    /// i18n / API message code (English dotted key).
    #[must_use]
    pub fn message_code(&self) -> &str {
        &self.message_code
    }

    /// Optional human-oriented detail (not for UI without translation when code suffices).
    #[must_use]
    pub fn detail(&self) -> Option<&str> {
        self.detail.as_deref()
    }
}

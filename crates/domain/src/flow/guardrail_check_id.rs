//! [`GuardrailCheckId`] stable check identifiers.

/// Machine-stable guardrail check id (snake_case token).
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct GuardrailCheckId(String);

impl GuardrailCheckId {
    /// Constructs a built-in check id (compile-time token, skips re-validation).
    #[must_use]
    pub(crate) fn builtin(token: &'static str) -> Self {
        Self(token.to_owned())
    }

    /// Validates and constructs an id.
    pub fn new(raw: impl Into<String>) -> Result<Self, super::error::FlowError> {
        let raw = raw.into();
        if raw.trim().is_empty() || raw.chars().any(char::is_whitespace) {
            return Err(super::error::FlowError::InvalidGuardrailCheckId(raw));
        }
        Ok(Self(raw))
    }

    /// Check token.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

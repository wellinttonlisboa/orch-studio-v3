//! One constitution / analyze gate finding.

/// Severity bucket for analyze output.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SpecAnalyzeSeverity {
    /// Blocks gate pass.
    Error,
    /// Warning only.
    Warning,
}

/// Single analyze finding.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SpecAnalyzeFinding {
    /// Severity.
    pub severity: SpecAnalyzeSeverity,
    /// Stable machine code.
    pub code: String,
    /// Human-readable detail.
    pub message: String,
}

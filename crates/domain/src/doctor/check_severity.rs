//! [`CheckSeverity`] for doctor probes.

/// Result severity of a single doctor check.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum CheckSeverity {
    /// Check passed.
    Pass,
    /// Non-blocking issue.
    Warn,
    /// Blocking issue.
    Fail,
}

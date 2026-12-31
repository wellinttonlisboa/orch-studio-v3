//! [`PipelineAttempt`] — a failed run that a later run may have retried.

/// One failed attempt of a pipeline step.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PipelineAttempt {
    /// Why the attempt failed, as a stable token.
    pub reason: String,
    /// How long the attempt ran, in milliseconds.
    pub duration_ms: u64,
    /// Whether a later run of the same step finished.
    pub retried: bool,
}

//! [`AutoFixLoopState`] — agent auto-fix iteration tracking.

/// Tracks automated fix attempts for blocker/major findings.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AutoFixLoopState {
    iteration: u32,
    max_iterations: u32,
    last_trigger_reason: Option<String>,
}

impl AutoFixLoopState {
    /// Default loop budget for auto-fix.
    pub const DEFAULT_MAX_ITERATIONS: u32 = 3;

    /// Fresh loop with the default budget.
    #[must_use]
    pub fn new() -> Self {
        Self {
            iteration: 0,
            max_iterations: Self::DEFAULT_MAX_ITERATIONS,
            last_trigger_reason: None,
        }
    }

    /// Completed auto-fix iterations.
    #[must_use]
    pub const fn iteration(&self) -> u32 {
        self.iteration
    }

    /// Maximum auto-fix iterations allowed.
    #[must_use]
    pub const fn max_iterations(&self) -> u32 {
        self.max_iterations
    }

    /// Why the last auto-fix iteration started.
    #[must_use]
    pub fn last_trigger_reason(&self) -> Option<&str> {
        self.last_trigger_reason.as_deref()
    }

    /// Whether another auto-fix iteration is allowed.
    #[must_use]
    pub const fn can_iterate(&self) -> bool {
        self.iteration < self.max_iterations
    }

    /// Sets the maximum iteration budget (e.g. when loading persisted state).
    #[must_use]
    pub const fn with_max_iterations(mut self, max_iterations: u32) -> Self {
        self.max_iterations = max_iterations;
        self
    }

    /// Records the start of another iteration.
    #[must_use]
    pub fn record_iteration(mut self, reason: impl Into<String>) -> Self {
        self.iteration = self.iteration.saturating_add(1);
        self.last_trigger_reason = Some(reason.into());
        self
    }
}

impl Default for AutoFixLoopState {
    fn default() -> Self {
        Self::new()
    }
}

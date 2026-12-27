//! [`TestLevelResult`] — pass/fail breakdown for one test tier.

use super::test_level::TestLevel;

/// Aggregated outcome for a single [`TestLevel`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TestLevelResult {
    level: TestLevel,
    passed: u32,
    failed: u32,
    skipped: u32,
    output_excerpt: String,
}

impl TestLevelResult {
    /// Creates a result row.
    #[must_use]
    pub fn new(
        level: TestLevel,
        passed: u32,
        failed: u32,
        skipped: u32,
        output_excerpt: impl Into<String>,
    ) -> Self {
        Self { level, passed, failed, skipped, output_excerpt: output_excerpt.into() }
    }

    /// Empty passing row for a tier with no collected evidence yet.
    #[must_use]
    pub fn empty(level: TestLevel) -> Self {
        Self::new(level, 0, 0, 0, "")
    }

    /// Tier.
    #[must_use]
    pub const fn level(&self) -> TestLevel {
        self.level
    }

    /// Passing test cases.
    #[must_use]
    pub const fn passed(&self) -> u32 {
        self.passed
    }

    /// Failing test cases.
    #[must_use]
    pub const fn failed(&self) -> u32 {
        self.failed
    }

    /// Skipped test cases.
    #[must_use]
    pub const fn skipped(&self) -> u32 {
        self.skipped
    }

    /// Truncated stdout/stderr evidence.
    #[must_use]
    pub fn output_excerpt(&self) -> &str {
        &self.output_excerpt
    }

    /// Total cases counted.
    #[must_use]
    pub const fn total(&self) -> u32 {
        self.passed + self.failed + self.skipped
    }

    /// Whether every executed case passed.
    #[must_use]
    pub const fn all_passed(&self) -> bool {
        self.failed == 0 && self.total() > 0
    }
}

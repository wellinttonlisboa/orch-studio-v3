//! [`TokenCounts`].

/// Tokens by what they cost. No token is in two of them.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct TokenCounts {
    /// Input that the model read for the first time, and did not keep.
    pub input: u64,
    /// Input read from the cache.
    pub cached: u64,
    /// Input written to the cache for some minutes.
    pub written: u64,
    /// Input written to the cache for an hour.
    pub written_long: u64,
    /// Output, reasoning included.
    pub output: u64,
}

impl TokenCounts {
    /// All of them.
    #[must_use]
    pub const fn total(&self) -> u64 {
        self.input
            .saturating_add(self.cached)
            .saturating_add(self.written)
            .saturating_add(self.written_long)
            .saturating_add(self.output)
    }

    /// Both together.
    #[must_use]
    pub const fn plus(self, other: Self) -> Self {
        Self {
            input: self.input.saturating_add(other.input),
            cached: self.cached.saturating_add(other.cached),
            written: self.written.saturating_add(other.written),
            written_long: self.written_long.saturating_add(other.written_long),
            output: self.output.saturating_add(other.output),
        }
    }
}

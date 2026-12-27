//! [`UsageLimit`].

/// The plan or the quota of the person ran out. It is a state of its own, not a failure.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct UsageLimit {
    /// When it can be used again, when the CLI tells.
    pub resets_at_unix_ms: Option<u64>,
}

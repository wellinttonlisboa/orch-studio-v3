//! [`ActivityEventId`].

/// Monotonic identifier of one activity event.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ActivityEventId(u64);

impl ActivityEventId {
    /// Creates an id. Zero is reserved for "before the first event".
    #[must_use]
    pub const fn new(value: u64) -> Self {
        Self(value)
    }

    /// Numeric value.
    #[must_use]
    pub const fn get(self) -> u64 {
        self.0
    }
}

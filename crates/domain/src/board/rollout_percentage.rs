//! [`RolloutPercentage`] — validated `0..=100` rollout share.

use super::error::BoardError;

/// Percentage of traffic receiving a staged rollout (`0`–`100`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct RolloutPercentage(u8);

impl RolloutPercentage {
    /// Creates a validated percentage.
    pub fn new(value: u8) -> Result<Self, BoardError> {
        if value > 100 {
            return Err(BoardError::InvalidRolloutPercentage(value));
        }
        Ok(Self(value))
    }

    /// Zero percent rollout.
    #[must_use]
    pub const fn zero() -> Self {
        Self(0)
    }

    /// Full rollout (`100`).
    #[must_use]
    pub const fn full() -> Self {
        Self(100)
    }

    /// Raw value for persistence.
    #[must_use]
    pub const fn value(self) -> u8 {
        self.0
    }
}

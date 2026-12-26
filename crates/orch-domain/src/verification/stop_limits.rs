//! [`StopLimits`] value object for bounded verification loops.

use super::error::VerificationError;

/// Caps and stop conditions for a verification gate dev/QA loop.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StopLimits {
    max_attempts: u32,
    no_progress_window: u32,
    timeout_secs: u64,
}

impl StopLimits {
    /// Maximum attempts allowed in one run.
    #[must_use]
    pub const fn max_attempts(self) -> u32 {
        self.max_attempts
    }

    /// Consecutive identical failure fingerprints before `NoProgress`.
    #[must_use]
    pub const fn no_progress_window(self) -> u32 {
        self.no_progress_window
    }

    /// Per-attempt command timeout in seconds.
    #[must_use]
    pub const fn timeout_secs(self) -> u64 {
        self.timeout_secs
    }

    /// Validates bounds and constructs stop limits.
    pub fn new(
        max_attempts: u32,
        no_progress_window: u32,
        timeout_secs: u64,
    ) -> Result<Self, VerificationError> {
        if !(1..=20).contains(&max_attempts) {
            return Err(VerificationError::InvalidStopLimits(format!(
                "max_attempts must be between 1 and 20, got {max_attempts}"
            )));
        }
        if no_progress_window < 1 || no_progress_window > max_attempts {
            return Err(VerificationError::InvalidStopLimits(format!(
                "no_progress_window must be between 1 and max_attempts ({max_attempts}), got {no_progress_window}"
            )));
        }
        if timeout_secs < 5 {
            return Err(VerificationError::InvalidStopLimits(format!(
                "timeout_secs must be at least 5, got {timeout_secs}"
            )));
        }
        Ok(Self { max_attempts, no_progress_window, timeout_secs })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_valid_limits() {
        let limits = StopLimits::new(5, 3, 30).expect("valid");
        assert_eq!(limits.max_attempts(), 5);
        assert_eq!(limits.no_progress_window(), 3);
        assert_eq!(limits.timeout_secs(), 30);
    }

    #[test]
    fn rejects_out_of_range() {
        assert!(StopLimits::new(0, 1, 10).is_err());
        assert!(StopLimits::new(21, 1, 10).is_err());
        assert!(StopLimits::new(5, 6, 10).is_err());
        assert!(StopLimits::new(5, 1, 4).is_err());
    }
}

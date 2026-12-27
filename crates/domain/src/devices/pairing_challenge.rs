//! [`PairingChallenge`] short-lived pairing code.

use super::error::DeviceError;

/// One-time pairing code presented to the user on the host.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PairingChallenge {
    code: String,
    expires_at_unix_ms: i64,
    consumed: bool,
}

impl PairingChallenge {
    /// Creates an unconsumed challenge.
    pub fn new(code: impl Into<String>, expires_at_unix_ms: i64) -> Result<Self, DeviceError> {
        let code = code.into();
        if code.len() < 6 || code.len() > 32 {
            return Err(DeviceError::InvalidPairingCode(code));
        }
        let valid = code.chars().all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_');
        if !valid {
            return Err(DeviceError::InvalidPairingCode(code));
        }
        Ok(Self { code, expires_at_unix_ms, consumed: false })
    }

    /// Rehydrates from storage.
    pub const fn restore(code: String, expires_at_unix_ms: i64, consumed: bool) -> Self {
        Self { code, expires_at_unix_ms, consumed }
    }

    /// Short code shown to the operator.
    #[must_use]
    pub fn code(&self) -> &str {
        &self.code
    }

    /// Absolute expiry (Unix ms).
    #[must_use]
    pub const fn expires_at_unix_ms(&self) -> i64 {
        self.expires_at_unix_ms
    }

    /// Whether the code was already used to complete pairing.
    #[must_use]
    pub const fn consumed(&self) -> bool {
        self.consumed
    }

    /// Whether the challenge can still be redeemed.
    pub const fn is_valid_at(&self, now_unix_ms: i64) -> bool {
        !self.consumed && now_unix_ms <= self.expires_at_unix_ms
    }

    /// Marks the challenge used.
    pub const fn consume(&mut self) {
        self.consumed = true;
    }
}

//! Clock millisecond helpers.

use super::{Clock, PortError};

/// Converts the clock port value to domain `i64` milliseconds.
pub fn domain_unix_ms(clock: &dyn Clock) -> Result<i64, PortError> {
    i64::try_from(clock.unix_millis())
        .map_err(|_| PortError::Validation("clock timestamp out of range".into()))
}

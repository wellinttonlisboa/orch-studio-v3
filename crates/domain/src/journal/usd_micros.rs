//! Integer USD micros helpers for journal economics.

const MICROS_PER_USD: f64 = 1_000_000.0;
/// USD float ceiling before micros scaling would exceed [`u64::MAX`].
const MAX_USD_F64: f64 = 18_446_744_073_709.55;

/// Converts optional floating USD into integer micros (rounded half away from zero).
#[must_use]
pub fn usd_to_micros(cost_usd: Option<f64>) -> Option<u64> {
    let value = cost_usd?;
    if !value.is_finite() || value < 0.0 {
        return None;
    }
    let scaled = value * MICROS_PER_USD;
    if scaled >= MAX_USD_F64 {
        return Some(u64::MAX);
    }
    Some(scaled.round() as u64)
}

/// Converts micros back to USD for legacy float fields.
#[must_use]
pub fn micros_to_usd(micros: u64) -> f64 {
    let minor = u32::try_from(micros % 1_000_000).unwrap_or(u32::MAX);
    let major = u32::try_from(micros / 1_000_000).unwrap_or(u32::MAX);
    f64::from(major) + f64::from(minor) / MICROS_PER_USD
}

#[cfg(test)]
mod tests {
    use super::{micros_to_usd, usd_to_micros};

    #[test]
    fn round_trip_micros() {
        assert_eq!(usd_to_micros(Some(0.01)), Some(10_000));
        assert!((micros_to_usd(10_000) - 0.01).abs() < f64::EPSILON);
    }
}

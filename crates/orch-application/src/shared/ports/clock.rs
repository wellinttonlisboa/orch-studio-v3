//! Time outbound port.

/// Supplies timestamps without tying the application core to a concrete clock crate.
pub trait Clock: Send + Sync {
    /// Current UTC instant in RFC3339 format.
    fn now_rfc3339(&self) -> String;
}

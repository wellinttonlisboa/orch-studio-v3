//! Update session behavior command.

/// Updates watchdog / input mode policy.
pub struct UpdateSessionBehaviorQuery {
    /// Session id.
    pub session_id: String,
    /// Quiet threshold seconds.
    pub quiet_after_secs: u32,
    /// Stop grace seconds.
    pub stop_grace_secs: u32,
    /// `steer` or `queue`.
    pub input_mode: String,
}

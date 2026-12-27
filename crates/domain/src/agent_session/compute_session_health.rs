//! Pure session health computation.

use super::session_health::SessionHealth;
use super::session_watchdog_policy::SessionWatchdogPolicy;

/// Derives health from timestamps and policy.
#[must_use]
pub fn compute_session_health(
    last_activity_unix_ms: i64,
    now_unix_ms: i64,
    policy: SessionWatchdogPolicy,
    stopping: bool,
) -> SessionHealth {
    if stopping {
        return SessionHealth::Stopping;
    }
    let elapsed_ms = now_unix_ms.saturating_sub(last_activity_unix_ms);
    let quiet_ms = i64::from(policy.quiet_after_secs) * 1_000;
    let stall_ms = quiet_ms.saturating_mul(2);
    if elapsed_ms >= stall_ms {
        SessionHealth::Stalled
    } else if elapsed_ms >= quiet_ms {
        SessionHealth::Quiet
    } else {
        SessionHealth::Healthy
    }
}

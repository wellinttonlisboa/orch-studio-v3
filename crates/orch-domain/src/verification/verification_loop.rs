//! Pure bounded verification loop evaluation (`goal → verify → stop`).

use super::gate_attempt::GateAttempt;
use super::gate_outcome::GateOutcome;
use super::stop_limits::StopLimits;

/// Resolves whether the loop should stop after the latest attempts.
///
/// Returns `Some(outcome)` when the loop must stop; `None` when another attempt is allowed.
#[must_use]
pub fn resolve_loop_outcome(attempts: &[GateAttempt], limits: StopLimits) -> Option<GateOutcome> {
    if let Some(last) = attempts.last() {
        if last.passed() {
            return Some(GateOutcome::Passed);
        }
        if last.outcome() == GateOutcome::Blocked {
            return Some(GateOutcome::Blocked);
        }
        if last.outcome() == GateOutcome::TimedOut {
            return Some(GateOutcome::TimedOut);
        }
    }

    if no_progress_detected(attempts, limits.no_progress_window()) {
        return Some(GateOutcome::NoProgress);
    }

    if attempts.len() >= limits.max_attempts() as usize {
        return Some(GateOutcome::CapReached);
    }

    None
}

/// Returns true when the last `window` failed attempts share the same output hash.
#[must_use]
pub fn no_progress_detected(attempts: &[GateAttempt], window: u32) -> bool {
    let window = window as usize;
    if attempts.len() < window || window < 2 {
        return false;
    }
    let tail = &attempts[attempts.len() - window..];
    if tail.iter().any(GateAttempt::passed) {
        return false;
    }
    let first_hash = tail[0].output_hash();
    tail.iter().all(|a| a.output_hash() == first_hash && !a.output_hash().is_empty())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::verification::GateAttempt;

    fn attempt(n: u32, passed: bool, hash: &str, outcome: GateOutcome) -> GateAttempt {
        GateAttempt::new(n, i32::from(!passed), hash.to_owned(), "x".into(), 10, passed, outcome)
            .expect("attempt")
    }

    #[test]
    fn stops_on_passed() {
        let limits = StopLimits::new(5, 2, 10).expect("limits");
        let attempts = vec![attempt(1, true, "a", GateOutcome::Passed)];
        assert_eq!(resolve_loop_outcome(&attempts, limits), Some(GateOutcome::Passed));
    }

    #[test]
    fn stops_on_cap_reached() {
        let limits = StopLimits::new(3, 2, 10).expect("limits");
        let attempts = vec![
            attempt(1, false, "a", GateOutcome::Failed),
            attempt(2, false, "b", GateOutcome::Failed),
            attempt(3, false, "c", GateOutcome::Failed),
        ];
        assert_eq!(resolve_loop_outcome(&attempts, limits), Some(GateOutcome::CapReached));
    }

    #[test]
    fn stops_on_no_progress() {
        let limits = StopLimits::new(10, 3, 10).expect("limits");
        let attempts = vec![
            attempt(1, false, "same", GateOutcome::Failed),
            attempt(2, false, "same", GateOutcome::Failed),
            attempt(3, false, "same", GateOutcome::Failed),
        ];
        assert_eq!(resolve_loop_outcome(&attempts, limits), Some(GateOutcome::NoProgress));
    }

    #[test]
    fn no_progress_before_cap_when_limits_equal() {
        let limits = StopLimits::new(3, 3, 10).expect("limits");
        let attempts = vec![
            attempt(1, false, "same", GateOutcome::Failed),
            attempt(2, false, "same", GateOutcome::Failed),
            attempt(3, false, "same", GateOutcome::Failed),
        ];
        assert_eq!(resolve_loop_outcome(&attempts, limits), Some(GateOutcome::NoProgress));
    }

    #[test]
    fn continues_when_window_not_met() {
        let limits = StopLimits::new(10, 3, 10).expect("limits");
        let attempts = vec![
            attempt(1, false, "a", GateOutcome::Failed),
            attempt(2, false, "b", GateOutcome::Failed),
        ];
        assert_eq!(resolve_loop_outcome(&attempts, limits), None);
    }
}

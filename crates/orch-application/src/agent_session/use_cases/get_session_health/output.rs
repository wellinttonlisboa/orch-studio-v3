//! Session health output.

use orch_domain::SessionHealth;

/// Health snapshot.
pub struct GetSessionHealthOutput {
    /// Derived health.
    pub health: SessionHealth,
}

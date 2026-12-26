//! Session health wire type.

use orch_domain::SessionHealth;
use serde::{Deserialize, Serialize};
use specta::Type;

/// Watchdog health snapshot.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct SessionHealthDto {
    /// Health token.
    pub health: String,
}

impl From<SessionHealth> for SessionHealthDto {
    fn from(value: SessionHealth) -> Self {
        Self { health: value.as_str().to_owned() }
    }
}

//! Project rule update payload for IPC and HTTP edges.

use serde::{Deserialize, Serialize};
use specta::Type;

/// Fields accepted when updating an existing project rule.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct UpdateRuleInputDto {
    /// Rule name.
    pub name: String,
    /// Human-readable description.
    pub description: String,
    /// Severity token.
    pub severity: String,
    /// Scope token.
    pub scope: String,
    /// Match pattern.
    pub pattern: String,
}

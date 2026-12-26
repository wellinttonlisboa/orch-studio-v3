//! Upsert secret HTTP body.

use std::fmt;

use serde::{Deserialize, Serialize};
use specta::Type;

/// Stores secret bytes and metadata together.
#[derive(Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct UpsertSecretBody {
    /// `global` or `project` scope route token.
    pub scope: String,
    /// Project id when scope is `project`.
    pub project_id: Option<String>,
    /// Secret key (`SCREAMING_SNAKE_CASE`).
    pub key: String,
    /// Human label.
    pub label: String,
    /// Optional description.
    pub description: Option<String>,
    /// Allowed agent profile slugs.
    pub allowed_agent_profile_slugs: Vec<String>,
    /// UTF-8 secret value. Omit or leave empty on update to change metadata only.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub value: Option<String>,
}

impl fmt::Debug for UpsertSecretBody {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("UpsertSecretBody")
            .field("scope", &self.scope)
            .field("project_id", &self.project_id)
            .field("key", &self.key)
            .field("label", &self.label)
            .field("description", &self.description)
            .field("allowed_agent_profile_slugs", &self.allowed_agent_profile_slugs)
            .field("value", &"[REDACTED]")
            .finish()
    }
}

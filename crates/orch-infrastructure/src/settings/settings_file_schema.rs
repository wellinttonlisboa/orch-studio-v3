//! JSON schema for settings persistence.

use std::collections::BTreeMap;

/// On-disk app settings document.
#[derive(Debug, serde::Serialize, serde::Deserialize)]
pub struct StoredAppSettings {
    /// Theme token.
    pub theme: String,
    /// Language token.
    pub language: String,
    /// Optional developer display name.
    pub developer_name: Option<String>,
    /// Optional developer email.
    pub developer_email: Option<String>,
    /// Optional developer handle.
    pub developer_handle: Option<String>,
    /// Optional global agent kind slug.
    pub global_agent_kind: Option<String>,
    /// Stage overrides keyed by stage token.
    pub stage_agent_kinds: BTreeMap<String, String>,
}

/// On-disk project agent defaults section.
#[derive(Debug, Default, serde::Serialize, serde::Deserialize)]
pub struct StoredProjectSettings {
    /// Optional project default agent slug.
    pub project_agent_kind: Option<String>,
    /// Stage overrides keyed by stage token.
    pub stage_agent_kinds: BTreeMap<String, String>,
}

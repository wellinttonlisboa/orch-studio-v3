//! Query input for replacing app settings.

use std::collections::BTreeMap;

/// Full settings replacement payload (parsed in the handler).
pub struct UpdateSettingsQuery {
    /// Theme token (`system`, `dark`, `light`).
    pub theme: String,
    /// Language token (`en`, `pt-BR`, `es`).
    pub language: String,
    /// Optional display name.
    pub developer_name: Option<String>,
    /// Optional email.
    pub developer_email: Option<String>,
    /// Optional handle.
    pub developer_handle: Option<String>,
    /// Optional global default agent slug.
    pub global_agent_kind: Option<String>,
    /// Stage override slugs keyed by stage token.
    pub stage_agent_kinds: BTreeMap<String, String>,
}

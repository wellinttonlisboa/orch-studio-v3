//! JSON schema for settings persistence.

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
}

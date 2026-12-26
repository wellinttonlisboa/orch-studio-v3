//! Query input for replacing app settings.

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
}

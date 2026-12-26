//! App settings transport contract.

use orch_domain::AppSettings;
use serde::{Deserialize, Serialize};
use specta::Type;
use utoipa::ToSchema;

/// Machine-wide settings on the wire.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type, ToSchema)]
pub struct AppSettingsDto {
    /// Theme token.
    pub theme: String,
    /// Language token.
    pub language: String,
    /// Optional developer name.
    pub developer_name: Option<String>,
    /// Optional developer email.
    pub developer_email: Option<String>,
    /// Optional developer handle.
    pub developer_handle: Option<String>,
}

impl From<AppSettings> for AppSettingsDto {
    fn from(value: AppSettings) -> Self {
        Self {
            theme: value.theme().as_str().to_owned(),
            language: value.language().as_str().to_owned(),
            developer_name: value.developer_profile().name().map(str::to_owned),
            developer_email: value.developer_profile().email().map(str::to_owned),
            developer_handle: value.developer_profile().handle().map(str::to_owned),
        }
    }
}

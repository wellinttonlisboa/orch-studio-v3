//! MCP sign-in landing DTO.

use std::fmt;

use serde::{Deserialize, Serialize};
use specta::Type;
use utoipa::ToSchema;

/// Address a browser on another computer ended on; it carries a one-time code.
#[derive(Clone, PartialEq, Eq, Serialize, Deserialize, Type, ToSchema)]
pub struct McpSignInLandingDto {
    /// The whole address.
    pub address: String,
}

impl fmt::Debug for McpSignInLandingDto {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("McpSignInLandingDto(***)")
    }
}

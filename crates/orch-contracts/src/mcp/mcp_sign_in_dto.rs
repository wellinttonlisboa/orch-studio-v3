//! MCP sign-in DTO.

use orch_domain::McpSignInProgress;
use serde::{Deserialize, Serialize};
use specta::Type;
use utoipa::ToSchema;

/// Where a sign-in stands.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type, ToSchema)]
pub struct McpSignInDto {
    /// `waiting`, `checking`, `done`, `cancelled` or `failed`.
    pub state: String,
    /// What the service said about a failure, untranslated.
    pub detail: Option<String>,
    /// Page to open.
    pub link: String,
    /// Address the browser comes back to.
    pub redirect: String,
}

impl From<McpSignInProgress> for McpSignInDto {
    fn from(value: McpSignInProgress) -> Self {
        Self {
            state: value.state.as_str().to_owned(),
            detail: value.state.detail().map(str::to_owned),
            link: value.link,
            redirect: value.redirect,
        }
    }
}

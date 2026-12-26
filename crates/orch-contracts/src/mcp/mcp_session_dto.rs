//! MCP session DTO.

use orch_domain::McpSignInSession;
use serde::{Deserialize, Serialize};
use specta::Type;
use utoipa::ToSchema;

/// A person signed in to a remote server; tokens are never sent.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type, ToSchema)]
pub struct McpSessionDto {
    /// Service that signed the person in.
    pub issuer: String,
    /// When, in Unix milliseconds.
    pub signed_in_at_unix_ms: i64,
    /// When the current access ends.
    pub expires_at_unix_ms: Option<i64>,
    /// Whether it renews by itself.
    pub renews: bool,
}

impl From<McpSignInSession> for McpSessionDto {
    fn from(value: McpSignInSession) -> Self {
        Self {
            issuer: value.issuer,
            signed_in_at_unix_ms: value.signed_in_at_unix_ms,
            expires_at_unix_ms: value.expires_at_unix_ms,
            renews: value.renews,
        }
    }
}

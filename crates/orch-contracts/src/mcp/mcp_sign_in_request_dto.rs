//! MCP sign-in request DTO.

use std::fmt;

use serde::{Deserialize, Serialize};
use specta::Type;
use utoipa::ToSchema;

/// Starts a sign-in.
#[derive(Clone, PartialEq, Eq, Serialize, Deserialize, Type, ToSchema)]
pub struct McpSignInRequestDto {
    /// Id of the app the person registered with the service, when it asks for one.
    pub client_id: Option<String>,
    /// Secret of that app.
    pub client_secret: Option<String>,
    /// Title of the page the browser ends on, in the language of the person.
    pub done_title: String,
    /// Text of that page.
    pub done_text: String,
    /// Title when it did not work.
    pub failed_title: String,
    /// Text when it did not work.
    pub failed_text: String,
}

impl fmt::Debug for McpSignInRequestDto {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "McpSignInRequestDto({:?}, ***)", self.client_id)
    }
}

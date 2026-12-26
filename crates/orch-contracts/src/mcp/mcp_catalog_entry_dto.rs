//! MCP catalog DTO.

use orch_domain::{McpCatalogEntry, McpCatalogSignIn};
use serde::{Deserialize, Serialize};
use specta::Type;
use utoipa::ToSchema;

use super::mcp_catalog_input_dto::McpCatalogInputDto;
use super::mcp_transport_dto::McpTransportDto;

/// A recommended server; its words live in the UI catalogs, by id.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type, ToSchema)]
pub struct McpCatalogEntryDto {
    /// Stable id.
    pub id: String,
    /// Name of the service.
    pub name: String,
    /// Who maintains the server.
    pub publisher: String,
    /// Whether the service itself maintains it.
    pub official: bool,
    /// Category token.
    pub category: String,
    /// Logo id.
    pub icon: Option<String>,
    /// Connection.
    pub transport: McpTransportDto,
    /// Values it asks for.
    pub inputs: Vec<McpCatalogInputDto>,
    /// `none`, `browser` or `registered_app`.
    pub sign_in: String,
    /// Page where the app is registered.
    pub setup_url: Option<String>,
}

impl From<&McpCatalogEntry> for McpCatalogEntryDto {
    fn from(value: &McpCatalogEntry) -> Self {
        let (sign_in, setup_url) = match &value.sign_in {
            McpCatalogSignIn::None => ("none", None),
            McpCatalogSignIn::Browser => ("browser", None),
            McpCatalogSignIn::RegisteredApp { setup_url } => {
                ("registered_app", Some(setup_url.clone()))
            }
        };
        Self {
            id: value.id.clone(),
            name: value.name.clone(),
            publisher: value.publisher.clone(),
            official: value.official,
            category: value.category.clone(),
            icon: value.icon.clone(),
            transport: McpTransportDto::from(&value.transport),
            inputs: value.inputs.iter().map(McpCatalogInputDto::from).collect(),
            sign_in: sign_in.to_owned(),
            setup_url,
        }
    }
}

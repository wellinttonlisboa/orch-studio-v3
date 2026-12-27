//! MCP registry server DTO.

use application::mcp::use_cases::FoundMcpServer;
use domain::McpPublisher;
use serde::{Deserialize, Serialize};
use specta::Type;

use super::mcp_registry_option_dto::McpRegistryOptionDto;

/// A server that somebody published in the registry.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct McpRegistryServerDto {
    /// Unique name.
    pub name: String,
    /// Name for people.
    pub title: String,
    /// Words of who published it.
    pub description: String,
    /// Version.
    pub version: String,
    /// `github` or `domain`: what the registry checked.
    pub publisher_kind: String,
    /// The account or the domain.
    pub publisher: String,
    /// Page of the code.
    pub repository: Option<String>,
    /// When this version was published.
    pub published_at: Option<String>,
    /// Id of the recommended server that is this same one.
    pub recommended: Option<String>,
    /// Ways to run it; empty when none is known.
    pub options: Vec<McpRegistryOptionDto>,
}

impl From<FoundMcpServer> for McpRegistryServerDto {
    fn from(value: FoundMcpServer) -> Self {
        let server = value.server;
        let missing = value.missing_programs;
        let (kind, publisher) = match server.publisher {
            McpPublisher::GitHub(account) => ("github", account),
            McpPublisher::Domain(domain) => ("domain", domain),
        };
        Self {
            name: server.name,
            title: server.title,
            description: server.description,
            version: server.version,
            publisher_kind: kind.to_owned(),
            publisher,
            repository: server.repository,
            published_at: server.published_at,
            recommended: value.recommended,
            options: server
                .options
                .iter()
                .map(|option| McpRegistryOptionDto::of(option, &missing))
                .collect(),
        }
    }
}

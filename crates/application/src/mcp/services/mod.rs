//! What several MCP use cases share.

mod mcp_credential_vault;
mod mcp_secret_reader;
mod mcp_server_key;
mod mcp_server_locator;
mod mcp_transport_resolver;

pub use mcp_credential_vault::McpCredentialVault;
pub use mcp_secret_reader::McpSecretReader;
pub use mcp_server_key::McpServerKey;
pub use mcp_server_locator::McpServerLocator;
pub use mcp_transport_resolver::McpTransportResolver;

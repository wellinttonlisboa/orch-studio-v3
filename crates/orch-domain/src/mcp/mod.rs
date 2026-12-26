//! MCP bounded context (servers, transports, probes, RAG exposure).

mod connected_mcp_server;
mod error;
mod mcp_probe_result;
mod mcp_rag_exposure;
mod mcp_server_config;
mod mcp_server_id;
mod mcp_server_scope;
mod mcp_tool_summary;
mod mcp_transport;
mod select_mcp_servers;

pub use connected_mcp_server::ConnectedMcpServer;
pub use error::McpError;
pub use mcp_probe_result::McpProbeResult;
pub use mcp_rag_exposure::McpRagExposure;
pub use mcp_server_config::McpServerConfig;
pub use mcp_server_id::McpServerId;
pub use mcp_server_scope::McpServerScope;
pub use mcp_tool_summary::McpToolSummary;
pub use mcp_transport::McpTransport;
pub use select_mcp_servers::select_mcp_servers;

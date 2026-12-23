//! MCP infrastructure adapters.

mod json_rpc_mcp_client;
pub mod persistence;

pub use json_rpc_mcp_client::JsonRpcMcpClient;
pub use persistence::{FileMcpRagExposureRepository, FileMcpServerRepository};

//! Allow or refuse one tool of an MCP server.

mod handler;
mod query;

pub use handler::SetMcpToolAllowedHandler;
pub use query::SetMcpToolAllowedQuery;

//! Add a recommended MCP server.

mod handler;
#[cfg(test)]
mod handler_test;
mod query;

pub use handler::AddCatalogMcpServerHandler;
pub use query::AddCatalogMcpServerQuery;

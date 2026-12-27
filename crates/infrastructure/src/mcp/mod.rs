//! MCP infrastructure adapters.

mod catalog;
pub mod persistence;
mod probe;
mod registry;
mod sign_in;

pub use catalog::BuiltinMcpCatalog;
pub use persistence::{
    FileMcpKnowledgeExposureRepository, FileMcpServerRepository, SqliteMcpCheckRepository,
};
pub use probe::JsonRpcMcpClient;
pub use registry::HttpMcpRegistry;
pub use sign_in::{BrowserMcpSignIn, OAuthMcpSessions};

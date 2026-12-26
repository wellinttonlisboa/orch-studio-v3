//! MCP infrastructure adapters.

mod catalog;
pub mod persistence;
mod probe;
mod sign_in;

pub use catalog::BuiltinMcpCatalog;
pub use persistence::{
    FileMcpRagExposureRepository, FileMcpServerRepository, SqliteMcpCheckRepository,
};
pub use probe::JsonRpcMcpClient;
pub use sign_in::{BrowserMcpSignIn, OAuthMcpSessions};

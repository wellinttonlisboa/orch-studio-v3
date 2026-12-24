//! [`ProjectWorkspace`] outbound port.

use async_trait::async_trait;
use orch_domain::ProjectPath;

use crate::shared::ports::PortError;

/// Host filesystem checks for project roots.
#[async_trait]
pub trait ProjectWorkspace: Send + Sync {
    /// Whether `path` exists and is a directory.
    async fn is_directory(&self, path: &ProjectPath) -> Result<bool, PortError>;

    /// Canonical absolute path when the directory exists and is readable.
    async fn try_canonicalize(&self, path: &ProjectPath) -> Option<String>;
}

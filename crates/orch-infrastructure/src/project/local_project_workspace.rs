//! Local filesystem [`ProjectWorkspace`] adapter.

use orch_application::project::ports::ProjectWorkspace;
use orch_application::shared::ports::PortError;
use orch_domain::ProjectPath;

/// Tokio-backed directory existence checks.
#[derive(Debug, Default, Clone, Copy)]
pub struct LocalProjectWorkspace;

#[async_trait::async_trait]
impl ProjectWorkspace for LocalProjectWorkspace {
    async fn is_directory(&self, path: &ProjectPath) -> Result<bool, PortError> {
        match tokio::fs::metadata(path.as_str()).await {
            Ok(meta) => Ok(meta.is_dir()),
            Err(err) if err.kind() == std::io::ErrorKind::NotFound => Ok(false),
            Err(err) => Err(PortError::Io(format!("metadata {}: {err}", path.as_str()))),
        }
    }

    async fn try_canonicalize(&self, path: &ProjectPath) -> Option<String> {
        tokio::fs::canonicalize(path.as_str())
            .await
            .ok()
            .map(|resolved| resolved.to_string_lossy().into_owned())
    }
}

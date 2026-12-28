//! [`GitIdentity`].

use async_trait::async_trait;

/// Who signs the commits of this computer.
#[async_trait]
pub trait GitIdentity: Send + Sync {
    /// The name in the settings of Git. None when nobody set it.
    async fn name(&self) -> Option<String>;
}

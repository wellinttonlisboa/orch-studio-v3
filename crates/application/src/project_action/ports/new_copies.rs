//! [`NewCopies`].

use async_trait::async_trait;

/// Copies of projects where nothing was prepared yet. Who makes a copy marks it.
#[async_trait]
pub trait NewCopies: Send + Sync {
    /// Whether a folder is in one.
    async fn is_new(&self, folder: &str) -> bool;

    /// Everything was prepared.
    async fn prepared(&self, folder: &str);
}

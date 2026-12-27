//! [`LocalPrograms`] outbound port.

use async_trait::async_trait;

/// Programs of this computer.
#[async_trait]
pub trait LocalPrograms: Send + Sync {
    /// Whether a program is where the terminal of the person would find it.
    async fn has(&self, name: &str) -> bool;
}

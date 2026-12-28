//! [`NewProjectDefaultsStore`].

use async_trait::async_trait;
use domain::NewProjectDefaults;

use crate::shared::ports::PortError;

/// Keeps what is done with new projects on this computer.
#[async_trait]
pub trait NewProjectDefaultsStore: Send + Sync {
    /// What was chosen, or what the app does without a choice.
    async fn load(&self) -> Result<NewProjectDefaults, PortError>;

    /// Replaces it.
    async fn save(&self, defaults: NewProjectDefaults) -> Result<(), PortError>;
}

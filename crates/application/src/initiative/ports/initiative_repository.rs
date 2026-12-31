//! [`InitiativeRepository`].

use async_trait::async_trait;
use domain::{Initiative, InitiativeId};

use crate::shared::ports::PortError;

/// Initiatives recorded by the app.
#[async_trait]
pub trait InitiativeRepository: Send + Sync {
    /// Every initiative, newest first.
    async fn list(&self) -> Result<Vec<Initiative>, PortError>;

    /// One initiative.
    async fn find(&self, id: &InitiativeId) -> Result<Option<Initiative>, PortError>;

    /// Next sequence number.
    async fn next_sequence(&self) -> Result<u64, PortError>;

    /// Inserts or replaces an initiative.
    async fn save(&self, initiative: &Initiative) -> Result<(), PortError>;
}

//! [`ConversationDefaultsRepository`].

use async_trait::async_trait;
use domain::{ConversationDefaults, ProjectId};

use crate::shared::ports::PortError;

/// Keeps how conversations begin, on this computer only: it is a taste of the person.
#[async_trait]
pub trait ConversationDefaultsRepository: Send + Sync {
    /// Choices of a project or, without one, the general ones.
    async fn load(&self, project_id: Option<&ProjectId>)
    -> Result<ConversationDefaults, PortError>;

    /// Replaces them.
    async fn save(
        &self,
        project_id: Option<&ProjectId>,
        defaults: &ConversationDefaults,
    ) -> Result<(), PortError>;
}

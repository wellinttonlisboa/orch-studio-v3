//! In-memory session grants after **Approve for session** decisions.

use orch_domain::AgentProfileSlug;
use orch_domain::{ProjectId, RequestedActionKind};

use crate::shared::ports::PortError;

/// Ephemeral grants for the running orch process (not persisted to disk).
#[async_trait::async_trait]
pub trait SessionPermissionGrantStore: Send + Sync {
    /// Returns true when the profile has a session grant for the action/project pair.
    async fn has_grant(
        &self,
        project_id: Option<&ProjectId>,
        profile_slug: &AgentProfileSlug,
        action_kind: RequestedActionKind,
    ) -> Result<bool, PortError>;

    /// Records a session grant.
    async fn grant(
        &self,
        project_id: Option<&ProjectId>,
        profile_slug: &AgentProfileSlug,
        action_kind: RequestedActionKind,
    ) -> Result<(), PortError>;
}

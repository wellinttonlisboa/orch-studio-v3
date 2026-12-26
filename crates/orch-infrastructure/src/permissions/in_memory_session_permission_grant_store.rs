//! [`SessionPermissionGrantStore`] in-process adapter.

use std::collections::HashSet;
use std::sync::Arc;

use async_trait::async_trait;
use orch_application::permissions::ports::SessionPermissionGrantStore;
use orch_application::shared::ports::PortError;
use orch_domain::{AgentProfileSlug, ProjectId, RequestedActionKind};
use tokio::sync::RwLock;

type GrantKey = (Option<ProjectId>, AgentProfileSlug, RequestedActionKind);

/// Ephemeral session grants for the running process.
pub struct InMemorySessionPermissionGrantStore {
    grants: Arc<RwLock<HashSet<GrantKey>>>,
}

impl InMemorySessionPermissionGrantStore {
    /// Creates an empty store.
    #[must_use]
    pub fn new() -> Self {
        Self { grants: Arc::new(RwLock::new(HashSet::new())) }
    }
}

impl Default for InMemorySessionPermissionGrantStore {
    fn default() -> Self {
        Self::new()
    }
}

fn normalize_project(project_id: Option<&ProjectId>) -> Option<ProjectId> {
    project_id.cloned()
}

#[async_trait]
impl SessionPermissionGrantStore for InMemorySessionPermissionGrantStore {
    async fn has_grant(
        &self,
        project_id: Option<&ProjectId>,
        profile_slug: &AgentProfileSlug,
        action_kind: RequestedActionKind,
    ) -> Result<bool, PortError> {
        let key = (normalize_project(project_id), profile_slug.clone(), action_kind);
        let grants = self.grants.read().await;
        Ok(grants.contains(&key))
    }

    async fn grant(
        &self,
        project_id: Option<&ProjectId>,
        profile_slug: &AgentProfileSlug,
        action_kind: RequestedActionKind,
    ) -> Result<(), PortError> {
        let key = (normalize_project(project_id), profile_slug.clone(), action_kind);
        {
            let mut grants = self.grants.write().await;
            grants.insert(key);
        }
        Ok(())
    }
}

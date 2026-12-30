//! Apply an approved registry sync.

use domain::{RegistryLock, RegistryOverview};

use super::preview_registry_sync::{PreviewRegistrySyncHandler, PreviewRegistrySyncQuery};
use crate::registry::registry_workspace::RegistryWorkspace;
use crate::shared::ports::PortError;

/// Apply a sync.
pub struct ApplyRegistrySyncQuery {
    /// Project id.
    pub project_id: String,
    /// When true, keep current commits of registries that still have untrusted executables.
    pub keep_pinned: bool,
    /// When true, trust every pending executable hash, then apply.
    pub approve_executables: bool,
}

/// Writes the lockfile, checks out commits, and materializes.
pub struct ApplyRegistrySyncHandler<'a> {
    workspace: &'a RegistryWorkspace,
}

impl<'a> ApplyRegistrySyncHandler<'a> {
    /// Creates the handler.
    #[must_use]
    pub const fn new(workspace: &'a RegistryWorkspace) -> Self {
        Self { workspace }
    }

    /// Applies the sync.
    pub async fn handle(
        &self,
        query: ApplyRegistrySyncQuery,
    ) -> Result<RegistryOverview, PortError> {
        let preview = PreviewRegistrySyncHandler::new(self.workspace)
            .handle(PreviewRegistrySyncQuery { project_id: query.project_id.clone() })
            .await?;
        let project_id = self.workspace.require_project(&query.project_id).await?;

        if query.approve_executables {
            for change in preview.executable_changes() {
                self.workspace.trusted.trust(&project_id, &change.hash().trust_key()).await?;
            }
        }

        let pending = PreviewRegistrySyncHandler::new(self.workspace)
            .handle(PreviewRegistrySyncQuery { project_id: query.project_id.clone() })
            .await?;

        let mut next = pending.proposed_lock().clone();
        if !pending.executable_changes().is_empty() {
            if query.keep_pinned || !query.approve_executables {
                next = keep_layers_with_executables(
                    pending.current_lock(),
                    pending.proposed_lock(),
                    pending.executable_changes(),
                );
            } else {
                return Err(PortError::invalid("registry.executable_untrusted", ""));
            }
        }

        self.workspace.lock.save(&project_id, &next).await?;
        let registries = self.workspace.catalog.list().await?;
        let now = self.workspace.clock.unix_millis();
        for registry in registries {
            if let Some(entry) = next.of_layer(registry.layer()) {
                self.workspace.cache.checkout(&registry, entry.commit()).await?;
                let saved = registry.synced(entry.commit().clone(), now, false);
                self.workspace.catalog.save(&saved).await?;
            }
        }

        let [skills, rules, hooks, workflows, profiles] =
            self.workspace.effective(&project_id).await?;
        let mut items = skills;
        items.extend(rules);
        items.extend(hooks);
        items.extend(workflows);
        items.extend(profiles);
        self.workspace.materializer.materialize(&project_id, &items).await?;
        self.workspace.overview(&project_id).await
    }
}

fn keep_layers_with_executables(
    current: &RegistryLock,
    proposed: &RegistryLock,
    executables: &[domain::ExecutableChange],
) -> RegistryLock {
    let mut next = proposed.clone();
    for change in executables {
        if let Some(entry) = current.of_layer(change.layer()) {
            next = next.with_entry(entry.clone());
        } else {
            next = next.without_layer(change.layer());
        }
    }
    next
}

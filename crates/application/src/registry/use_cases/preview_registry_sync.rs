//! Preview a registry sync.

use std::collections::BTreeMap;

use domain::{
    ChangeKind, ExecutableChange, ItemKind, ItemOrigin, ItemSlug, LockEntry, RegistryLock,
    SyncChange, SyncPreview,
};

use crate::registry::registry_workspace::RegistryWorkspace;
use crate::shared::ports::PortError;

/// Preview sync of a project.
pub struct PreviewRegistrySyncQuery {
    /// Project id.
    pub project_id: String,
}

/// Fetches registries and builds the sync preview.
pub struct PreviewRegistrySyncHandler<'a> {
    workspace: &'a RegistryWorkspace,
}

impl<'a> PreviewRegistrySyncHandler<'a> {
    /// Creates the handler.
    #[must_use]
    pub const fn new(workspace: &'a RegistryWorkspace) -> Self {
        Self { workspace }
    }

    /// Builds the preview without writing the lockfile.
    pub async fn handle(&self, query: PreviewRegistrySyncQuery) -> Result<SyncPreview, PortError> {
        let project_id = self.workspace.require_project(&query.project_id).await?;
        let registries = self.workspace.catalog.list().await?;
        let current = self.workspace.lock.load(&project_id).await?;
        let overrides = self.workspace.overrides.list(&project_id).await?;
        let mut proposed = current.clone();
        let mut incoming = Vec::new();
        let mut changes = Vec::new();
        let mut executable_changes = Vec::new();
        let mut updates = 0_u32;
        let mut up_to_date = Vec::new();

        for registry in &registries {
            let remote = self.workspace.cache.fetch(registry).await?;
            let locked = current.of_layer(registry.layer()).map(|entry| entry.commit().clone());
            let moved = locked.as_ref().is_none_or(|commit| {
                commit.as_str() != remote.as_str()
                    && !remote.as_str().starts_with(commit.as_str())
                    && !commit.as_str().starts_with(remote.as_str())
            });
            if moved {
                updates += 1;
                incoming.extend(
                    self.workspace
                        .cache
                        .incoming_commits(registry, locked.as_ref(), &remote, registry.layer())
                        .await?,
                );
                let before = if let Some(commit) = locked.as_ref() {
                    self.workspace.items.items_at(registry, commit).await?
                } else {
                    Vec::new()
                };
                let after = self.workspace.items.items_at(registry, &remote).await?;
                changes.extend(diff_items(registry.layer(), &before, &after, &overrides));
                executable_changes.extend(
                    executable_diff(registry.layer(), &before, &after, self.workspace, &project_id)
                        .await?,
                );
                proposed = proposed.with_entry(LockEntry::new(
                    registry.layer(),
                    registry.url().clone(),
                    registry.git_ref().clone(),
                    remote,
                ));
            } else {
                up_to_date.push(registry.layer());
                if locked.is_none() {
                    proposed = proposed.with_entry(LockEntry::new(
                        registry.layer(),
                        registry.url().clone(),
                        registry.git_ref().clone(),
                        remote,
                    ));
                }
            }
        }

        Ok(SyncPreview::new(domain::SyncPreviewDraft {
            fetched_at_unix_ms: self.workspace.clock.unix_millis(),
            registries_with_updates: updates,
            up_to_date_layers: up_to_date,
            incoming_commits: incoming,
            changes,
            executable_changes,
            proposed_lock: proposed,
            current_lock: current,
        }))
    }
}

type ItemPair<'a> = (Option<&'a domain::RegistryItem>, Option<&'a domain::RegistryItem>);

fn diff_items(
    layer: domain::RegistryLayer,
    before: &[domain::RegistryItem],
    after: &[domain::RegistryItem],
    overrides: &[domain::RegistryItem],
) -> Vec<SyncChange> {
    let mut keys: BTreeMap<(ItemKind, ItemSlug), ItemPair<'_>> = BTreeMap::new();
    for item in before {
        keys.entry((item.kind(), item.slug().clone())).or_default().0 = Some(item);
    }
    for item in after {
        keys.entry((item.kind(), item.slug().clone())).or_default().1 = Some(item);
    }
    let mut changes = Vec::new();
    for ((kind, slug), (old, new)) in keys {
        let change = match (old, new) {
            (None, Some(_)) => ChangeKind::Added,
            (Some(_), None) => ChangeKind::Removed,
            (Some(left), Some(right))
                if left.version() != right.version() || left.body() != right.body() =>
            {
                ChangeKind::Changed
            }
            _ => continue,
        };
        let preserved = overrides.iter().any(|item| item.kind() == kind && item.slug() == &slug);
        changes.push(SyncChange::new(
            kind,
            slug,
            ItemOrigin::Layer(layer),
            change,
            old.map(|item| item.version().clone()),
            new.map(|item| item.version().clone()),
            preserved,
        ));
    }
    changes
}

async fn executable_diff(
    layer: domain::RegistryLayer,
    before: &[domain::RegistryItem],
    after: &[domain::RegistryItem],
    workspace: &RegistryWorkspace,
    project_id: &domain::ProjectId,
) -> Result<Vec<ExecutableChange>, PortError> {
    let mut found = Vec::new();
    for item in after.iter().filter(|item| item.is_executable()) {
        let previous =
            before.iter().find(|old| old.kind() == item.kind() && old.slug() == item.slug());
        let changed = previous.is_none_or(|old| old.executable() != item.executable());
        if !changed {
            continue;
        }
        let Some(hash) = item.content_hash() else {
            continue;
        };
        let trusted = workspace
            .trusted
            .are_trusted(project_id, &[hash.trust_key()])
            .await?
            .first()
            .copied()
            .unwrap_or(false);
        if trusted {
            continue;
        }
        found.push(ExecutableChange::new(
            item.slug().clone(),
            layer,
            previous.and_then(|old| old.executable().map(str::to_owned)),
            item.executable().unwrap_or(""),
            hash.clone(),
            previous.is_none(),
        ));
    }
    let _ = RegistryLock::empty();
    Ok(found)
}

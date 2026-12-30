//! Resolve the effective set by slug.

use std::collections::BTreeMap;

use super::effective_item::EffectiveItem;
use super::item_kind::ItemKind;
use super::item_origin::ItemOrigin;
use super::item_pin::ItemPin;
use super::item_resolution::ItemResolution;
use super::item_slug::ItemSlug;
use super::registry_item::RegistryItem;

/// Items of every origin, before resolution.
#[derive(Debug, Clone, Default)]
pub struct LayeredItems {
    /// Items keyed by origin rank, lowest first.
    pub items: Vec<RegistryItem>,
}

/// Resolves one kind by slug. Project > Workspace > User > Organization. Pins keep the current item.
#[must_use]
pub fn resolve_effective(
    kind: ItemKind,
    layered: &[RegistryItem],
    overrides: &[RegistryItem],
    pins: &[ItemPin],
) -> Vec<EffectiveItem> {
    let mut by_slug: BTreeMap<ItemSlug, Vec<&RegistryItem>> = BTreeMap::new();
    for item in layered.iter().chain(overrides.iter()) {
        if item.kind() != kind {
            continue;
        }
        by_slug.entry(item.slug().clone()).or_default().push(item);
    }

    let mut resolved = Vec::new();
    for (slug, mut candidates) in by_slug {
        candidates.sort_by_key(|item| item.origin().rank());
        let Some(winner) = candidates.last().copied() else {
            continue;
        };
        let pin = pins.iter().find(|pin| pin.kind() == kind && pin.slug() == &slug);
        let (item, pinned) = pin.map_or_else(
            || (winner.clone(), false),
            |pin| {
                let kept = candidates
                    .iter()
                    .copied()
                    .find(|candidate| candidate.version() == pin.version())
                    .unwrap_or(winner);
                (kept.clone(), true)
            },
        );

        let resolution = if pinned {
            pin.map_or(ItemResolution::Inherited, |pin| ItemResolution::Pinned {
                commit: pin.commit().clone(),
            })
        } else if item.origin() == ItemOrigin::Project {
            let previous = candidates.iter().rev().nth(1).copied();
            previous.map_or(ItemResolution::Inherited, |prev| ItemResolution::Overrides {
                origin: prev.origin(),
                version: prev.version().clone(),
            })
        } else if candidates.len() > 1 {
            let previous = candidates
                .iter()
                .copied()
                .filter(|candidate| candidate.origin().rank() < item.origin().rank())
                .max_by_key(|candidate| candidate.origin().rank());
            previous.map_or(ItemResolution::Inherited, |prev| ItemResolution::Overrides {
                origin: prev.origin(),
                version: prev.version().clone(),
            })
        } else {
            ItemResolution::Inherited
        };

        resolved.push(EffectiveItem::new(item, resolution, pinned));
    }
    resolved
}

#[cfg(test)]
mod tests {
    use super::resolve_effective;
    use crate::registry::{
        CommitSha, ItemKind, ItemOrigin, ItemPin, ItemResolution, ItemSlug, ItemVersion,
        RegistryItem, RegistryLayer,
    };

    fn item(slug: &str, version: &str, origin: ItemOrigin) -> RegistryItem {
        RegistryItem::new(
            ItemKind::Skill,
            ItemSlug::new(slug).expect("slug"),
            ItemVersion::new(version).expect("version"),
            "desc",
            "body",
            origin,
        )
    }

    #[test]
    fn workspace_overrides_organization_and_project_overrides_workspace() {
        let layered = vec![
            item("api-contract-first", "2.0.0", ItemOrigin::Layer(RegistryLayer::Organization)),
            item("api-contract-first", "2.1.0", ItemOrigin::Layer(RegistryLayer::Workspace)),
            item("java-outbox-kafka", "1.2.0", ItemOrigin::Layer(RegistryLayer::Workspace)),
        ];
        let overrides = vec![item("java-outbox-kafka", "1.3.0", ItemOrigin::Project)];
        let resolved = resolve_effective(ItemKind::Skill, &layered, &overrides, &[]);
        let api = resolved.iter().find(|own| own.item().slug().as_str() == "api-contract-first");
        let java = resolved.iter().find(|own| own.item().slug().as_str() == "java-outbox-kafka");
        let api = api.expect("api");
        let java = java.expect("java");
        assert_eq!(api.item().version().as_str(), "2.1.0");
        assert!(matches!(
            api.resolution(),
            ItemResolution::Overrides {
                origin: ItemOrigin::Layer(RegistryLayer::Organization),
                ..
            }
        ));
        assert_eq!(java.item().origin(), ItemOrigin::Project);
        assert!(matches!(
            java.resolution(),
            ItemResolution::Overrides { origin: ItemOrigin::Layer(RegistryLayer::Workspace), .. }
        ));
    }

    #[test]
    fn a_pin_keeps_the_current_version() {
        let layered = vec![
            item("pr-review", "1.4.2", ItemOrigin::Layer(RegistryLayer::User)),
            item("pr-review", "1.5.0", ItemOrigin::Layer(RegistryLayer::User)),
        ];
        let pin = ItemPin::new(
            ItemKind::Skill,
            ItemSlug::new("pr-review").expect("slug"),
            ItemVersion::new("1.4.2").expect("version"),
            CommitSha::new("7bd20f4").expect("sha"),
        );
        let resolved = resolve_effective(ItemKind::Skill, &layered, &[], &[pin]);
        let item = resolved.first().expect("item");
        assert_eq!(item.item().version().as_str(), "1.4.2");
        assert!(item.is_pinned());
        assert!(matches!(item.resolution(), ItemResolution::Pinned { .. }));
    }

    #[test]
    fn a_single_organization_item_is_inherited() {
        let layered =
            vec![item("architecture-ddd", "1.0.0", ItemOrigin::Layer(RegistryLayer::Organization))];
        let resolved = resolve_effective(ItemKind::Skill, &layered, &[], &[]);
        assert!(matches!(resolved[0].resolution(), ItemResolution::Inherited));
    }
}

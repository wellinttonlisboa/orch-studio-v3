//! Effective item transport contract.

use domain::{EffectiveItem, ItemResolution};
use serde::{Deserialize, Serialize};
use specta::Type;

/// One resolved item on the wire.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct EffectiveItemDto {
    /// Kind.
    pub kind: String,
    /// Slug.
    pub slug: String,
    /// Description.
    pub description: String,
    /// Version.
    pub version: String,
    /// Origin: project, organization, user, workspace.
    pub origin: String,
    /// inherited, overrides, or pinned.
    pub resolution: String,
    /// Origin that lost, when resolution is overrides.
    pub overrides_origin: Option<String>,
    /// Version that lost.
    pub overrides_version: Option<String>,
    /// Commit when pinned.
    pub pinned_commit: Option<String>,
    /// Whether a pin holds the item.
    pub pinned: bool,
    /// Whether the project owns a local override.
    pub local_override: bool,
}

impl From<&EffectiveItem> for EffectiveItemDto {
    fn from(value: &EffectiveItem) -> Self {
        let item = value.item();
        let (overrides_origin, overrides_version, pinned_commit) = match value.resolution() {
            ItemResolution::Inherited => (None, None, None),
            ItemResolution::Overrides { origin, version } => {
                (Some(origin.as_str().to_owned()), Some(version.as_str().to_owned()), None)
            }
            ItemResolution::Pinned { commit } => (None, None, Some(commit.short().to_owned())),
        };
        Self {
            kind: item.kind().as_str().to_owned(),
            slug: item.slug().as_str().to_owned(),
            description: item.description().to_owned(),
            version: item.version().as_str().to_owned(),
            origin: item.origin().as_str().to_owned(),
            resolution: value.resolution().kind().to_owned(),
            overrides_origin,
            overrides_version,
            pinned_commit,
            pinned: value.is_pinned(),
            local_override: item.origin() == domain::ItemOrigin::Project,
        }
    }
}

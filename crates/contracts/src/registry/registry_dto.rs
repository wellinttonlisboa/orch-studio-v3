//! Registry transport contract.

use domain::Registry;
use serde::{Deserialize, Serialize};
use specta::Type;

/// One configured registry on the wire.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct RegistryDto {
    /// Id.
    pub id: String,
    /// Display name.
    pub name: String,
    /// Git URL.
    pub url: String,
    /// Host and path without the scheme.
    pub display_url: String,
    /// Tag or branch.
    pub git_ref: String,
    /// Whether the ref is a tag.
    pub ref_is_tag: bool,
    /// Layer: organization, user, or workspace.
    pub layer: String,
    /// Pinned commit.
    pub commit: Option<String>,
    /// Short commit.
    pub commit_short: Option<String>,
    /// Last sync, unix ms.
    #[specta(type = Option<f64>)]
    pub last_sync_unix_ms: Option<u64>,
    /// up_to_date, updates_available, or error.
    pub status: String,
    /// Error code when status is error.
    pub error_code: Option<String>,
}

impl From<&Registry> for RegistryDto {
    fn from(value: &Registry) -> Self {
        Self {
            id: value.id().as_str().to_owned(),
            name: value.name().to_owned(),
            url: value.url().as_str().to_owned(),
            display_url: value.url().display_host(),
            git_ref: value.git_ref().as_str().to_owned(),
            ref_is_tag: value.git_ref().is_tag(),
            layer: match value.layer() {
                domain::RegistryLayer::Organization => "organization".to_owned(),
                domain::RegistryLayer::User => "user".to_owned(),
                domain::RegistryLayer::Workspace => "workspace".to_owned(),
            },
            commit: value.commit().map(|sha| sha.as_str().to_owned()),
            commit_short: value.commit().map(|sha| sha.short().to_owned()),
            last_sync_unix_ms: value.last_sync_unix_ms(),
            status: value.status().as_str().to_owned(),
            error_code: value.error_code().map(str::to_owned),
        }
    }
}

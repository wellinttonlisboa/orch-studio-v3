//! Project transport contract.

use domain::Project;
use serde::{Deserialize, Serialize};
use specta::Type;

use super::project_icon_dto::ProjectIconDto;

/// Project summary on the wire.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct ProjectDto {
    /// Stable id slug.
    pub id: String,
    /// Display label.
    pub display_name: String,
    /// Workspace root path.
    pub path: String,
    /// Favorite flag.
    pub favorite: bool,
    /// Last activation timestamp (RFC3339 UTC).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_opened_at: Option<String>,
    /// Stack tags for catalog filters.
    pub stack_tags: Vec<String>,
    /// Catalog kind (`repository` or `standalone_rag`).
    pub kind: String,
    /// Lightweight readiness (`ready` or `needs_setup`).
    pub health_status: String,
    /// The icon that the person chose.
    pub icon: Option<ProjectIconDto>,
    /// When it was put away.
    #[specta(type = Option<f64>)]
    pub archived_at_unix_ms: Option<i64>,
}

impl From<Project> for ProjectDto {
    fn from(value: Project) -> Self {
        Self::from(&value)
    }
}

impl From<&Project> for ProjectDto {
    fn from(value: &Project) -> Self {
        let catalog = value.catalog();
        Self {
            id: value.id().as_str().to_owned(),
            display_name: value.display_name().as_str().to_owned(),
            path: value.path().as_str().to_owned(),
            favorite: catalog.favorite(),
            last_opened_at: catalog.last_opened_at().map(str::to_owned),
            stack_tags: catalog.stack_tags().to_vec(),
            kind: catalog.kind().as_str().to_owned(),
            health_status: catalog.health_status().as_str().to_owned(),
            icon: catalog.icon().map(Into::into),
            archived_at_unix_ms: catalog.archived_at_unix_ms(),
        }
    }
}

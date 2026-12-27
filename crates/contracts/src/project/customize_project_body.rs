//! How a project shows in the app.

use serde::{Deserialize, Serialize};
use specta::Type;

use super::project_icon_dto::ProjectIconDto;

/// Name and icon of a project.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct CustomizeProjectBody {
    /// Its name.
    pub display_name: String,
    /// Its icon, or none to have one made from the name.
    pub icon: Option<ProjectIconDto>,
}

/// Puts a project away, or brings it back.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct ArchiveProjectBody {
    /// Whether it goes away.
    pub archived: bool,
}

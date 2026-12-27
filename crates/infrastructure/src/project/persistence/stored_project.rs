//! Document of a registered project.

use base64::Engine;
use base64::prelude::BASE64_STANDARD;
use domain::{ProjectColor, ProjectIcon, ProjectIconText};
use serde::{Deserialize, Serialize};

#[derive(Debug, Deserialize, Serialize)]
pub(super) struct StoredProject {
    pub(super) id: String,
    pub(super) display_name: String,
    pub(super) path: String,
    #[serde(default)]
    pub(super) favorite: bool,
    #[serde(default)]
    pub(super) last_opened_at: Option<String>,
    #[serde(default)]
    pub(super) stack_tags: Vec<String>,
    #[serde(default = "default_kind")]
    pub(super) kind: String,
    #[serde(default = "default_health")]
    pub(super) health_status: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(super) icon: Option<StoredProjectIcon>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(super) archived_at_unix_ms: Option<i64>,
}

#[derive(Debug, Deserialize, Serialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub(super) enum StoredProjectIcon {
    Initials {
        text: String,
        color: String,
    },
    Emoji {
        text: String,
        color: String,
    },
    /// In base 64.
    Image {
        data: String,
    },
}

impl From<&ProjectIcon> for StoredProjectIcon {
    fn from(own: &ProjectIcon) -> Self {
        let parts =
            |own: &ProjectIconText| (own.text().to_owned(), own.color().as_str().to_owned());
        match own {
            ProjectIcon::Initials(own) => {
                let (text, color) = parts(own);
                Self::Initials { text, color }
            }
            ProjectIcon::Emoji(own) => {
                let (text, color) = parts(own);
                Self::Emoji { text, color }
            }
            ProjectIcon::Image(own) => Self::Image { data: BASE64_STANDARD.encode(own.bytes()) },
        }
    }
}

impl StoredProjectIcon {
    /// Nothing for one that this version does not know: the project matters more than its icon.
    pub(super) fn read(self) -> Option<ProjectIcon> {
        match self {
            Self::Initials { text, color } => {
                ProjectIcon::initials(&text, ProjectColor::parse(&color).ok()?).ok()
            }
            Self::Emoji { text, color } => {
                ProjectIcon::emoji(&text, ProjectColor::parse(&color).ok()?).ok()
            }
            Self::Image { data } => ProjectIcon::image(BASE64_STANDARD.decode(data).ok()?).ok(),
        }
    }
}

fn default_kind() -> String {
    domain::ProjectKind::default().as_str().to_owned()
}

fn default_health() -> String {
    domain::ProjectHealthStatus::default().as_str().to_owned()
}

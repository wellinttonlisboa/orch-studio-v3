//! Icon of a project.

use base64::Engine;
use base64::prelude::BASE64_STANDARD;
use domain::{ProjectColor, ProjectError, ProjectIcon};
use serde::{Deserialize, Serialize};
use specta::Type;

/// How a project is told from the others.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum ProjectIconDto {
    /// One or two letters.
    Initials {
        /// The letters.
        text: String,
        /// `violet`, `blue`, `cyan`, `green`, `amber`, `red`, `pink`, or `slate`.
        color: String,
    },
    /// An emoji.
    Emoji {
        /// The emoji.
        text: String,
        /// The same colors.
        color: String,
    },
    /// A picture.
    Image {
        /// The file, as a `data:` address.
        data: String,
    },
}

impl From<&ProjectIcon> for ProjectIconDto {
    fn from(own: &ProjectIcon) -> Self {
        match own {
            ProjectIcon::Initials(own) => Self::Initials {
                text: own.text().to_owned(),
                color: own.color().as_str().to_owned(),
            },
            ProjectIcon::Emoji(own) => {
                Self::Emoji { text: own.text().to_owned(), color: own.color().as_str().to_owned() }
            }
            ProjectIcon::Image(own) => {
                let data = BASE64_STANDARD.encode(own.bytes());
                Self::Image { data: format!("data:{};base64,{data}", own.kind().media_type()) }
            }
        }
    }
}

impl TryFrom<ProjectIconDto> for ProjectIcon {
    type Error = ProjectError;

    fn try_from(own: ProjectIconDto) -> Result<Self, Self::Error> {
        match own {
            ProjectIconDto::Initials { text, color } => {
                Self::initials(&text, ProjectColor::parse(&color)?)
            }
            ProjectIconDto::Emoji { text, color } => {
                Self::emoji(&text, ProjectColor::parse(&color)?)
            }
            ProjectIconDto::Image { data } => {
                let data = data.split_once(',').map_or(data.as_str(), |(_, own)| own);
                let bytes = BASE64_STANDARD.decode(data);
                Self::image(bytes.map_err(|_| ProjectError::InvalidIcon(String::new()))?)
            }
        }
    }
}

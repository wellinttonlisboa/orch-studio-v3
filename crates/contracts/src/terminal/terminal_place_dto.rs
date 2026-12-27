//! Whose folder a terminal opens in.

use domain::{AgentSessionId, CardId, ProjectId, TerminalPlace};
use serde::{Deserialize, Serialize};
use specta::Type;

/// The home folder, or the one of a project, of a card, or of a conversation.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum TerminalPlaceDto {
    Home,
    Project { project_id: String },
    Card { project_id: String, card_id: String },
    Conversation { project_id: String, session_id: String },
}

impl From<TerminalPlace> for TerminalPlaceDto {
    fn from(value: TerminalPlace) -> Self {
        let text = |id: &ProjectId| id.as_str().to_owned();
        match value {
            TerminalPlace::Home => Self::Home,
            TerminalPlace::Project(id) => Self::Project { project_id: text(&id) },
            TerminalPlace::Card(id, card) => {
                Self::Card { project_id: text(&id), card_id: card.as_str().to_owned() }
            }
            TerminalPlace::Conversation(id, session) => Self::Conversation {
                project_id: text(&id),
                session_id: session.as_str().to_owned(),
            },
        }
    }
}

impl TryFrom<TerminalPlaceDto> for TerminalPlace {
    /// The code of what is wrong.
    type Error = String;

    fn try_from(value: TerminalPlaceDto) -> Result<Self, Self::Error> {
        let project = |id: String| ProjectId::new(id).map_err(|e| e.to_string());
        Ok(match value {
            TerminalPlaceDto::Home => Self::Home,
            TerminalPlaceDto::Project { project_id } => Self::Project(project(project_id)?),
            TerminalPlaceDto::Card { project_id, card_id } => {
                Self::Card(project(project_id)?, CardId::new(card_id).map_err(|e| e.to_string())?)
            }
            TerminalPlaceDto::Conversation { project_id, session_id } => Self::Conversation(
                project(project_id)?,
                AgentSessionId::new(session_id).map_err(|e| e.to_string())?,
            ),
        })
    }
}

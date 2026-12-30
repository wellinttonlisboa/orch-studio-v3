//! What a person picked for a request, besides the words.

use domain::{PermissionCeiling, QueuedAttachment};

use crate::agent_session::NewAttachment;
use crate::shared::ports::PortError;

/// Model, effort, permission and attachments of a request.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct QueuedChoice {
    /// Model to request; none leaves the choice to the provider.
    pub model_id: Option<String>,
    /// Reasoning depth to request; none leaves the choice to the provider.
    pub reasoning_effort: Option<String>,
    /// What the agent may do without asking.
    pub permission_ceiling: String,
    /// What comes with the request.
    pub attachments: Vec<QueuedAttachment>,
}

impl QueuedChoice {
    /// The default: the provider's model, and asking before sensitive actions.
    #[must_use]
    pub fn asking() -> Self {
        Self {
            model_id: None,
            reasoning_effort: None,
            permission_ceiling: PermissionCeiling::ApprovalRequired.as_str().to_owned(),
            attachments: Vec::new(),
        }
    }

    /// Reads the tokens, or refuses a value that is not one of them.
    pub fn parse(
        model_id: Option<String>,
        reasoning_effort: Option<String>,
        permission_ceiling: Option<String>,
        attachments: Vec<QueuedAttachment>,
    ) -> Result<Self, PortError> {
        let permission_ceiling = permission_ceiling
            .filter(|own| !own.trim().is_empty())
            .unwrap_or_else(|| PermissionCeiling::ApprovalRequired.as_str().to_owned());
        PermissionCeiling::from_str_token(&permission_ceiling).map_err(PortError::rejected)?;
        if let Some(effort) = reasoning_effort.as_deref().filter(|own| !own.is_empty()) {
            domain::ReasoningEffort::from_str_token(effort).map_err(PortError::rejected)?;
        }
        if let Some(model) = model_id.as_deref().filter(|own| !own.is_empty()) {
            domain::ModelId::new(model).map_err(PortError::rejected)?;
        }
        Ok(Self {
            model_id: model_id.filter(|own| !own.trim().is_empty()),
            reasoning_effort: reasoning_effort.filter(|own| !own.trim().is_empty()),
            permission_ceiling,
            attachments,
        })
    }
}

/// Turns what a person attached into what a conversation takes.
pub fn attachments_of(queued: &[QueuedAttachment]) -> Result<Vec<NewAttachment>, PortError> {
    queued.iter().cloned().map(attachment_of).collect()
}

fn attachment_of(queued: QueuedAttachment) -> Result<NewAttachment, PortError> {
    Ok(match queued {
        QueuedAttachment::Image { name, data } => {
            let bytes = decode_image(&data)
                .ok_or_else(|| PortError::invalid("attachment.not_an_image", name.clone()))?;
            NewAttachment::Image { name, bytes }
        }
        QueuedAttachment::Text { name, terminal, text } => NewAttachment::Text {
            name,
            origin: if terminal {
                domain::TextOrigin::Terminal
            } else {
                domain::TextOrigin::Computer
            },
            text,
        },
        QueuedAttachment::ProjectFile { path, lines } => {
            NewAttachment::Mention(domain::MessageAttachment::ProjectFile { path, lines })
        }
        QueuedAttachment::ProjectFolder { path } => {
            NewAttachment::Mention(domain::MessageAttachment::ProjectFolder { path })
        }
        QueuedAttachment::Card { id, title } => {
            NewAttachment::Mention(domain::MessageAttachment::Card { id, title })
        }
        QueuedAttachment::Issue { number, title } => {
            NewAttachment::Mention(domain::MessageAttachment::Issue { number, title })
        }
        QueuedAttachment::Skill { slug } => {
            NewAttachment::Mention(domain::MessageAttachment::Skill { slug })
        }
    })
}

fn decode_image(data: &str) -> Option<Vec<u8>> {
    fn value(byte: u8) -> Option<u8> {
        match byte {
            b'A'..=b'Z' => Some(byte - b'A'),
            b'a'..=b'z' => Some(byte - b'a' + 26),
            b'0'..=b'9' => Some(byte - b'0' + 52),
            b'+' => Some(62),
            b'/' => Some(63),
            _ => None,
        }
    }
    let clean: Vec<u8> = data.bytes().filter(|own| !own.is_ascii_whitespace()).collect();
    if !clean.len().is_multiple_of(4) {
        return None;
    }
    let mut out = Vec::with_capacity(clean.len() / 4 * 3);
    for chunk in clean.chunks(4) {
        let pad = usize::from(chunk[2] == b'=') + usize::from(chunk[3] == b'=');
        let a = value(chunk[0])?;
        let b = value(chunk[1])?;
        let c = if chunk[2] == b'=' { 0 } else { value(chunk[2])? };
        let d = if chunk[3] == b'=' { 0 } else { value(chunk[3])? };
        out.push((a << 2) | (b >> 4));
        if pad < 2 {
            out.push((b << 4) | (c >> 2));
        }
        if pad < 1 {
            out.push((c << 6) | d);
        }
    }
    Some(out)
}

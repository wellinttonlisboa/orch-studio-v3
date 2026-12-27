//! [`NewAttachment`].

use domain::{AgentSessionId, ImageKind, MessageAttachment, TextOrigin};

use super::ports::AttachmentStore;
use crate::shared::ports::PortError;

/// Largest picture: in base 64 it has the 5 MB that the models take. The screen makes larger ones
/// smaller before.
const MAX_IMAGE_BYTES: usize = 3_750_000;
const MAX_TEXT_BYTES: usize = 1024 * 1024;
const MAX_ATTACHMENTS: usize = 20;

/// Something that comes with a message, before the conversation keeps it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum NewAttachment {
    /// A picture.
    Image {
        /// Name of its file.
        name: String,
        /// The file.
        bytes: Vec<u8>,
    },
    /// A text that is not in the project.
    Text {
        /// Name of its file, or empty.
        name: String,
        /// Where it came from.
        origin: TextOrigin,
        /// The text.
        text: String,
    },
    /// Something that the app finds by itself when the message goes.
    Mention(MessageAttachment),
}

/// Checks everything first, so that nothing is kept of a message that is refused.
pub(super) async fn keep_attachments(
    store: &dyn AttachmentStore,
    session_id: &AgentSessionId,
    new: Vec<NewAttachment>,
) -> Result<Vec<MessageAttachment>, PortError> {
    if new.len() > MAX_ATTACHMENTS {
        return Err(PortError::invalid("attachment.too_many", MAX_ATTACHMENTS.to_string()));
    }
    for own in &new {
        check(own)?;
    }
    let mut kept = Vec::with_capacity(new.len());
    for own in new {
        kept.push(match own {
            NewAttachment::Image { name, bytes } => {
                let kind = ImageKind::of(&bytes);
                let kind = kind.ok_or_else(|| not_an_image(&name))?;
                MessageAttachment::Image { id: store.keep(session_id, bytes).await?, name, kind }
            }
            NewAttachment::Text { name, origin, text } => {
                let lines = u32::try_from(text.lines().count()).unwrap_or(u32::MAX);
                let id = store.keep(session_id, text.into_bytes()).await?;
                MessageAttachment::Text { id, name, origin, lines }
            }
            NewAttachment::Mention(own) => own,
        });
    }
    Ok(kept)
}

fn check(own: &NewAttachment) -> Result<(), PortError> {
    match own {
        NewAttachment::Image { name, bytes } if ImageKind::of(bytes).is_none() => {
            Err(not_an_image(name))
        }
        NewAttachment::Image { name, bytes } if bytes.len() > MAX_IMAGE_BYTES => {
            Err(PortError::invalid("attachment.image_too_large", name.clone()))
        }
        NewAttachment::Text { name, text, .. } if text.len() > MAX_TEXT_BYTES => {
            Err(PortError::invalid("attachment.text_too_large", name.clone()))
        }
        NewAttachment::Text { name, text, .. } if text.contains('\0') => {
            Err(PortError::invalid("attachment.not_text", name.clone()))
        }
        _ => Ok(()),
    }
}

fn not_an_image(name: &str) -> PortError {
    PortError::invalid("attachment.not_an_image", name.to_owned())
}

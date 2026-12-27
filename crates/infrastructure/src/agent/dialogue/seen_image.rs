//! [`SeenImage`].

use application::shared::ports::PortError;
use base64::Engine;
use base64::prelude::BASE64_STANDARD;
use domain::{AgentTask, ImageKind};

/// A picture as it travels in a message.
pub struct SeenImage {
    pub media_type: &'static str,
    /// In base 64.
    pub data: String,
}

impl SeenImage {
    /// The pictures of a task.
    pub fn of(task: &AgentTask) -> Result<Vec<Self>, PortError> {
        let read = |path: &str, kind: ImageKind| {
            let bytes = std::fs::read(path).map_err(|e| PortError::Io(format!("image: {e}")))?;
            Ok(Self { media_type: kind.media_type(), data: BASE64_STANDARD.encode(bytes) })
        };
        task.images.iter().map(|own| read(&own.path, own.kind)).collect()
    }
}

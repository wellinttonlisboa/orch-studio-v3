//! What comes with the messages of a conversation.

use application::agent_session::NewAttachment;
use application::agent_session::use_cases::{ReadMessageImageHandler, ReadMessageImageQuery};
use application::shared::ports::PortError;
use axum::Router;
use axum::extract::{DefaultBodyLimit, Path, State};
use axum::http::header::{CACHE_CONTROL, CONTENT_TYPE, HeaderName, X_CONTENT_TYPE_OPTIONS};
use axum::response::IntoResponse;
use axum::routing::get;
use base64::Engine;
use base64::prelude::BASE64_STANDARD;
use contracts::agent_session::NewAttachmentBody;
use domain::{MessageAttachment, TextOrigin};

use crate::routes::api_error::ApiError;
use crate::state::AppState;

/// Room for a message with many pictures.
const MAX_BODY_BYTES: usize = 110 * 1024 * 1024;

pub(super) fn routes() -> Router<AppState> {
    let image = "/api/projects/{id}/agent-sessions/{session_id}/images/{attachment_id}";
    Router::new().route(image, get(read_image))
}

/// Lets the files of a message in.
pub(super) fn with_files() -> DefaultBodyLimit {
    DefaultBodyLimit::max(MAX_BODY_BYTES)
}

/// What a request brings, as the conversation takes it.
pub(super) fn taken(body: Vec<NewAttachmentBody>) -> Result<Vec<NewAttachment>, PortError> {
    body.into_iter().map(one).collect()
}

fn one(body: NewAttachmentBody) -> Result<NewAttachment, PortError> {
    Ok(NewAttachment::Mention(match body {
        NewAttachmentBody::Image { name, data } => {
            let bytes = BASE64_STANDARD.decode(data);
            let bytes =
                bytes.map_err(|_| PortError::invalid("attachment.not_an_image", name.clone()))?;
            return Ok(NewAttachment::Image { name, bytes });
        }
        NewAttachmentBody::Text { name, terminal, text } => {
            let origin = if terminal { TextOrigin::Terminal } else { TextOrigin::Computer };
            return Ok(NewAttachment::Text { name, origin, text });
        }
        NewAttachmentBody::ProjectFile { path, lines } => {
            MessageAttachment::ProjectFile { path, lines }
        }
        NewAttachmentBody::ProjectFolder { path } => MessageAttachment::ProjectFolder { path },
        NewAttachmentBody::Card { id, title } => MessageAttachment::Card { id, title },
        NewAttachmentBody::Issue { number, title } => MessageAttachment::Issue { number, title },
        NewAttachmentBody::Skill { slug } => MessageAttachment::Skill { slug },
    }))
}

async fn read_image(
    State(state): State<AppState>,
    Path((project_id, session_id, attachment_id)): Path<(String, String, String)>,
) -> Result<impl IntoResponse, ApiError> {
    let handler = ReadMessageImageHandler::new(
        state.runtime.agent_sessions(),
        state.runtime.queued_messages(),
        state.runtime.attachments(),
    );
    let query = ReadMessageImageQuery { project_id, session_id, attachment_id };
    let (kind, bytes) = handler.handle(query).await?;
    let headers: [(HeaderName, &str); 3] = [
        (CONTENT_TYPE, kind.media_type()),
        (X_CONTENT_TYPE_OPTIONS, "nosniff"),
        (CACHE_CONTROL, "private, no-store"),
    ];
    Ok((headers, bytes))
}

//! Sends the messages that wait in a conversation when its agent ends, while the app is open.

use std::sync::Arc;

use application::agent_session::use_cases::SendQueuedMessageHandler;
use bootstrap::Runtime;
use domain::AgentRunOwner;
use tracing::warn;

/// Never ends. A message that does not go stays in its queue.
pub async fn keep(runtime: Arc<Runtime>) {
    loop {
        let (project_id, owner) = runtime.agent_run_ends().next().await;
        let AgentRunOwner::Conversation(session_id) = owner else { continue };
        let runtime = Arc::clone(&runtime);
        // Beginning an agent takes a moment, and other conversations do not wait for it.
        tokio::spawn(async move {
            let handler = SendQueuedMessageHandler::new(runtime.conversation_turns());
            let (project, session) = (project_id.as_str(), session_id.as_str());
            if let Err(error) = handler.advance(project.to_owned(), session.to_owned()).await {
                warn!(%error, session, "the next message of a conversation did not go");
            }
        });
    }
}

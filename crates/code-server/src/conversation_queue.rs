//! What happens in a conversation when its agent ends, while the app is open: an agent that soon
//! forgets tells what it learned, and then the messages that wait go.

use std::sync::Arc;

use application::agent_session::use_cases::{
    LearnFromConversationHandler, SendQueuedMessageHandler,
};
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
            let (project, session) = (project_id.as_str(), session_id.as_str());
            let learn = LearnFromConversationHandler::new(
                runtime.conversation_turns(),
                runtime.learning(),
                runtime.agent_run_history(),
            );
            match learn.when_full(project.to_owned(), session.to_owned()).await {
                // The queue goes on when this one ends.
                Ok(true) => return,
                Ok(false) => {}
                Err(error) => warn!(%error, session, "a conversation did not tell what it learned"),
            }
            let handler = SendQueuedMessageHandler::new(runtime.conversation_turns());
            if let Err(error) = handler.advance(project.to_owned(), session.to_owned()).await {
                warn!(%error, session, "the next message of a conversation did not go");
            }
        });
    }
}

//! What happens when an agent ends, while the app is open. In a conversation, an agent that soon
//! forgets tells what it learned, and then the messages that wait go. In a card, the next tasks go.

use std::sync::Arc;

use application::agent_session::use_cases::{
    LearnFromConversationHandler, SendQueuedMessageHandler,
};
use application::board::use_cases::continue_card_tasks::ContinueCardTasksHandler;
use bootstrap::Runtime;
use domain::AgentRunOwner;
use tracing::warn;

/// Never ends. A message that does not go stays in its queue.
pub async fn keep(runtime: Arc<Runtime>) {
    loop {
        let (project_id, owner) = runtime.agent_run_ends().next().await;
        let runtime = Arc::clone(&runtime);
        let session_id = match owner {
            AgentRunOwner::Conversation(session_id) => session_id,
            AgentRunOwner::Card(card_id) => {
                tokio::spawn(async move {
                    let handler = ContinueCardTasksHandler { start: runtime.start_card_run() };
                    match handler.advance(&project_id, &card_id).await {
                        Ok(true) => return,
                        Ok(false) => {}
                        Err(error) => {
                            warn!(%error, card = card_id.as_str(), "the next tasks did not begin");
                        }
                    }
                    let send = runtime.send_card_follow_up();
                    if let Err(error) = send.advance(&project_id, &card_id).await {
                        warn!(%error, card = card_id.as_str(), "the next follow-up did not go");
                    }
                });
                continue;
            }
        };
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

//! [`AskCopyMergeHandler`].

use domain::{
    AgentSession, AgentSessionMessageRole, ConflictedFile, MergeQuestion, MergeWork,
    PermissionCeiling, merge_question,
};

use super::send_agent_session_message::MAX_CONVERSATION_CHARS;
use crate::agent_session::ConversationTurns;
use crate::agent_session::conversation_turns::{TurnMessage, WhileWorking};
use crate::agent_session::ports::{MergeWorks, SessionCopies};
use crate::agent_session::session_with_copy::SessionWithCopy;
use crate::shared::ports::PortError;

/// What to ask an agent.
pub struct AskCopyMergeQuery {
    /// The conversation.
    pub session_id: String,
    /// Ids of the conflicts. Empty for every one that is open.
    pub conflicts: Vec<String>,
}

/// Asks the agent of a conversation how the conflicts of its copy could end. It knows why it
/// changed each line. Its answer waits for the person.
pub struct AskCopyMergeHandler<'a> {
    /// Begins the turn.
    pub turns: ConversationTurns<'a>,
    /// The copies.
    pub copies: &'a dyn SessionCopies,
    /// What was decided.
    pub works: &'a dyn MergeWorks,
}

impl AskCopyMergeHandler<'_> {
    /// Returns as soon as the agent begins.
    pub async fn handle(&self, query: AskCopyMergeQuery) -> Result<(), PortError> {
        let (projects, sessions) = (self.turns.projects, self.turns.sessions);
        let own = SessionWithCopy::find(projects, sessions, query.session_id).await?;
        let files = self.copies.merge(&own.project, &own.copy).await?.conflicts;
        let work = self.works.load(&own.project, &own.copy).await?;
        let wanted = if query.conflicts.is_empty() {
            let ids = files.iter().flat_map(ConflictedFile::conflict_ids);
            ids.filter(|id| work.answer(id).is_none()).map(ToOwned::to_owned).collect()
        } else {
            query.conflicts
        };
        let request = if wanted.is_empty() { None } else { merge_question(&files, &wanted) };
        let request = request.ok_or_else(|| PortError::missing("session.nothing_to_ask", ""))?;

        let begun = self.begin(&own, request).await;
        if begun.is_err() {
            let forget = Box::new(|work: &mut MergeWork| work.asked.clear());
            self.works.change(&own.project, &own.copy, forget).await?;
        }
        begun
    }

    async fn begin(&self, own: &SessionWithCopy, request: MergeQuestion) -> Result<(), PortError> {
        let project_id = own.session.project_id().as_str().to_owned();
        let session_id = own.session.id().as_str().to_owned();
        let quiet = self.turns.quiet(project_id, session_id, WhileWorking::Refuse).await?;
        // Kept before it begins: a fast agent may answer before this returns.
        let ids = request.ids;
        let ask = Box::new(move |work: &mut MergeWork| work.ask(ids));
        self.works.change(&own.project, &own.copy, ask).await?;
        let message = TurnMessage {
            role: AgentSessionMessageRole::Merge,
            content: request.text,
            attachments: Vec::new(),
            // Whatever the person allows it, now it only reads.
            ceiling: Some(PermissionCeiling::ReadOnly),
            queued_id: None,
        };
        let next = |session: &AgentSession| session.next_turn(MAX_CONVERSATION_CHARS);
        self.turns.begin(quiet, message, next).await
    }
}

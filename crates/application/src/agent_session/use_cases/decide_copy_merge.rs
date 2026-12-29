//! [`DecideCopyMergeHandler`].

use domain::{MergeChoice, MergeWork};

use crate::agent_session::ports::{AgentSessionRepository, MergeWorks};
use crate::agent_session::session_with_copy::SessionWithCopy;
use crate::project::ports::ProjectRepository;
use crate::shared::ports::PortError;

/// What a person says about the conflicts of a copy.
pub enum MergeDecision {
    /// How each of these ends. Without a choice it is open again.
    Choose(Vec<(String, Option<MergeChoice>)>),
    /// To begin again: nothing was decided or proposed.
    StartOver,
}

/// Keeps what a person decided. The project stays as it is until the copy goes to it.
pub struct DecideCopyMergeHandler<'a> {
    /// Where the copies come from.
    pub projects: &'a dyn ProjectRepository,
    /// The conversations.
    pub sessions: &'a dyn AgentSessionRepository,
    /// What was decided.
    pub works: &'a dyn MergeWorks,
}

impl DecideCopyMergeHandler<'_> {
    /// Gives everything that was decided until now.
    pub async fn handle(
        &self,
        session_id: String,
        decision: MergeDecision,
    ) -> Result<MergeWork, PortError> {
        let own = SessionWithCopy::find(self.projects, self.sessions, session_id).await?;
        let change = move |work: &mut MergeWork| match decision {
            MergeDecision::StartOver => *work = MergeWork::default(),
            MergeDecision::Choose(choices) => {
                for (id, choice) in choices {
                    match choice {
                        Some(choice) => work.choices.insert(id, choice),
                        None => work.choices.remove(&id),
                    };
                }
            }
        };
        self.works.change(&own.project, &own.copy, Box::new(change)).await
    }
}

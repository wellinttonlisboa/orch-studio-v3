//! What agents looked for and nobody wrote: [`ListUnansweredSearchesHandler`] and
//! [`ForgetUnansweredSearchHandler`].

use domain::{ProjectId, UnansweredSearch};

use crate::agent_session::ports::AgentSessionRepository;
use crate::board::ports::BoardRepository;
use crate::knowledge::ports::UnansweredSearches;
use crate::knowledge::services::OriginTitles;
use crate::shared::ports::PortError;

/// A search, with the title of who made it. None when it is gone.
pub type UnansweredSearchView = (UnansweredSearch, Option<String>);

/// Lists them, the latest first.
pub struct ListUnansweredSearchesHandler<'a> {
    /// The searches.
    pub unanswered: &'a dyn UnansweredSearches,
    /// Titles of cards.
    pub boards: &'a dyn BoardRepository,
    /// Titles of conversations.
    pub sessions: &'a dyn AgentSessionRepository,
}

impl ListUnansweredSearchesHandler<'_> {
    /// Runs the use case.
    pub async fn handle(&self, project_id: String) -> Result<Vec<UnansweredSearchView>, PortError> {
        let project_id = ProjectId::new(project_id).map_err(PortError::rejected)?;
        let mut titles = OriginTitles::new(self.boards, self.sessions);
        let mut views = Vec::new();
        for own in self.unanswered.list(&project_id).await? {
            let title = titles.of(&project_id, &own.owner).await;
            views.push((own, title));
        }
        Ok(views)
    }
}

/// Takes one off the list: a person answered it, or it is not worth it.
pub struct ForgetUnansweredSearchHandler<'a> {
    /// The searches.
    pub unanswered: &'a dyn UnansweredSearches,
}

impl ForgetUnansweredSearchHandler<'_> {
    /// Runs the use case.
    pub async fn handle(&self, project_id: String, text: &str) -> Result<(), PortError> {
        let project_id = ProjectId::new(project_id).map_err(PortError::rejected)?;
        self.unanswered.forget(&project_id, text).await
    }
}

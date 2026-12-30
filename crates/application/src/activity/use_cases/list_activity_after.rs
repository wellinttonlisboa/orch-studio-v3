//! [`ListActivityAfterHandler`].

use crate::activity::ActivityEvent;
use crate::activity::ports::ActivityEventLog;
use crate::shared::ports::PortError;

/// Events after a given id, for SSE resume.
pub struct ListActivityAfterQuery {
    /// Last id the client already has. Zero means from the oldest kept event.
    pub after: u64,
}

/// Reads recent activity events.
pub struct ListActivityAfterHandler<'a> {
    log: &'a dyn ActivityEventLog,
}

impl<'a> ListActivityAfterHandler<'a> {
    /// Creates the handler.
    #[must_use]
    pub const fn new(log: &'a dyn ActivityEventLog) -> Self {
        Self { log }
    }

    /// Oldest first.
    pub async fn handle(
        &self,
        query: ListActivityAfterQuery,
    ) -> Result<Vec<ActivityEvent>, PortError> {
        self.log.after(query.after).await
    }
}

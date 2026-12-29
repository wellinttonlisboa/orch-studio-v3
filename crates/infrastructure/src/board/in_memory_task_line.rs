//! [`InMemoryTaskLine`].

use std::collections::HashMap;
use std::sync::{Mutex, PoisonError};

use application::board::ports::{TaskLine, TasksInLine};
use domain::{CardId, ProjectId};

/// Lives as long as the app.
#[derive(Default)]
pub struct InMemoryTaskLine(Mutex<HashMap<(ProjectId, CardId), TasksInLine>>);

impl TaskLine for InMemoryTaskLine {
    fn put(&self, project_id: &ProjectId, card_id: &CardId, line: TasksInLine) {
        let mut lines = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        lines.insert((project_id.clone(), card_id.clone()), line);
    }

    fn take(&self, project_id: &ProjectId, card_id: &CardId) -> Option<TasksInLine> {
        let mut lines = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        lines.remove(&(project_id.clone(), card_id.clone()))
    }
}

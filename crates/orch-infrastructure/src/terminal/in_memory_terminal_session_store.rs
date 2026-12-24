//! In-memory [`TerminalSessionStore`] adapter.

use std::collections::HashMap;

use orch_application::shared::ports::PortError;
use orch_application::terminal::ports::TerminalSessionStore;
use orch_domain::{TerminalSession, TerminalSessionId};

/// Process-local terminal session registry.
pub struct InMemoryTerminalSessionStore {
    sessions: tokio::sync::Mutex<HashMap<String, TerminalSession>>,
}

impl InMemoryTerminalSessionStore {
    /// Empty registry.
    #[must_use]
    pub fn new() -> Self {
        Self { sessions: tokio::sync::Mutex::new(HashMap::new()) }
    }
}

impl Default for InMemoryTerminalSessionStore {
    fn default() -> Self {
        Self::new()
    }
}

#[async_trait::async_trait]
impl TerminalSessionStore for InMemoryTerminalSessionStore {
    async fn save(&self, session: &TerminalSession) -> Result<(), PortError> {
        self.sessions.lock().await.insert(session.id().as_str().to_owned(), session.clone());
        Ok(())
    }

    async fn get(&self, id: &TerminalSessionId) -> Result<Option<TerminalSession>, PortError> {
        Ok(self.sessions.lock().await.get(id.as_str()).cloned())
    }

    async fn list(&self) -> Result<Vec<TerminalSession>, PortError> {
        let mut items: Vec<_> = self.sessions.lock().await.values().cloned().collect();
        items.sort_by_key(|b| std::cmp::Reverse(b.created_at_unix_ms()));
        Ok(items)
    }

    async fn update(&self, session: &TerminalSession) -> Result<(), PortError> {
        let mut guard = self.sessions.lock().await;
        if !guard.contains_key(session.id().as_str()) {
            return Err(PortError::NotFound("terminal session not found".into()));
        }
        guard.insert(session.id().as_str().to_owned(), session.clone());
        drop(guard);
        Ok(())
    }
}

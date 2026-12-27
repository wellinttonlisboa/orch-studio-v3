//! [`ConversationLocks`].

use std::collections::HashMap;
use std::sync::{Arc, Mutex, PoisonError};

use domain::AgentSessionId;
use tokio::sync::OwnedMutexGuard;

/// One turn begins at a time in each conversation: the queue and the person may both want to.
#[derive(Default)]
pub struct ConversationLocks(Mutex<HashMap<String, Arc<tokio::sync::Mutex<()>>>>);

impl ConversationLocks {
    /// Waits for whoever is beginning a turn there.
    pub(super) async fn hold(&self, id: &AgentSessionId) -> OwnedMutexGuard<()> {
        let own = {
            let mut locks = self.0.lock().unwrap_or_else(PoisonError::into_inner);
            Arc::clone(locks.entry(id.as_str().to_owned()).or_default())
        };
        own.lock_owned().await
    }
}

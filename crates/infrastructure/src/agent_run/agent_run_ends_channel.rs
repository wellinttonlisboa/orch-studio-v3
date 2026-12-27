//! [`AgentRunEndsChannel`].

use application::agent_run::ports::AgentRunEnds;
use async_trait::async_trait;
use domain::{AgentRunOwner, ProjectId};
use tokio::sync::{Mutex, mpsc};

type End = (ProjectId, AgentRunOwner);

/// Ends of runs, kept until somebody listens.
pub struct AgentRunEndsChannel {
    told: mpsc::UnboundedSender<End>,
    waiting: Mutex<mpsc::UnboundedReceiver<End>>,
}

impl Default for AgentRunEndsChannel {
    fn default() -> Self {
        let (told, waiting) = mpsc::unbounded_channel();
        Self { told, waiting: Mutex::new(waiting) }
    }
}

#[async_trait]
impl AgentRunEnds for AgentRunEndsChannel {
    fn tell(&self, project_id: &ProjectId, owner: &AgentRunOwner) {
        // Whoever listens lives inside of this.
        let _ = self.told.send((project_id.clone(), owner.clone()));
    }

    async fn next(&self) -> End {
        let next = self.waiting.lock().await.recv().await;
        match next {
            Some(end) => end,
            // Never: this side keeps the other one open.
            None => std::future::pending().await,
        }
    }
}

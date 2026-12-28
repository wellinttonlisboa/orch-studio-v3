//! [`AgentUpdateDesk`].

use domain::AgentUpdate;

/// Keeps the updates that were asked for while the app is open, in the order they were asked.
pub trait AgentUpdateDesk: Send + Sync {
    /// Each one, with the slug of its CLI.
    fn all(&self) -> Vec<(String, AgentUpdate)>;

    /// The one of a CLI.
    fn get(&self, kind: &str) -> Option<AgentUpdate>;

    /// Keeps it in place of the one before.
    fn put(&self, kind: &str, update: AgentUpdate);

    /// Forgets it.
    fn remove(&self, kind: &str);

    /// Adds a line to what its command wrote.
    fn write(&self, kind: &str, line: String);
}

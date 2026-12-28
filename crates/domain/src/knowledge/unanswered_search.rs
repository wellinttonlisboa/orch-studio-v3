//! [`UnansweredSearch`].

use crate::AgentRunOwner;

/// Something that agents looked for and the project does not say.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UnansweredSearch {
    /// In the words of the agent.
    pub text: String,
    /// Who looked for it the last time.
    pub owner: AgentRunOwner,
    /// How many times.
    pub times: u32,
    /// The last time.
    pub last_at_unix_ms: i64,
}

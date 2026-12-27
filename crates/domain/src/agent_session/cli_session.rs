//! [`CliSession`].

/// What a CLI keeps of a conversation, so that a message does not bring the earlier ones again.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CliSession {
    /// Provider CLI that keeps it.
    pub provider_slug: String,
    /// Its name in the CLI.
    pub id: String,
    /// How many messages of the conversation it knows, from the first.
    pub known_messages: usize,
    /// What it cost until now.
    pub cost_micro_usd: u64,
    /// Whether the CLI sums it up when it is asked to.
    pub sums_up: bool,
}

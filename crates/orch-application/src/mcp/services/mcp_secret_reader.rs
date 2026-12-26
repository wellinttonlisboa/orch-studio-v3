//! [`McpSecretReader`].

use orch_domain::AgentProfileSlug;

/// Who a server is being connected for.
#[derive(Debug, Clone, Copy)]
pub enum McpSecretReader<'a> {
    /// An agent run; free sessions have no profile.
    Agent(Option<&'a AgentProfileSlug>),
    /// The person who asked to test the server.
    Person,
}

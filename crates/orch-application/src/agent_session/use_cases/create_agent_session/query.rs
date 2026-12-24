//! [`CreateAgentSessionQuery`].

/// Creates a new empty agent session.
pub struct CreateAgentSessionQuery {
    /// Registered project id.
    pub project_id: String,
    /// Display title for the session.
    pub title: String,
    /// Configured agent provider slug.
    pub provider_slug: String,
}

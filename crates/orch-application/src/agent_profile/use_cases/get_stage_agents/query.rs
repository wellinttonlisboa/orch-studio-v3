//! [`GetStageAgentsQuery`].

/// Asks for the agents of a project or, without one, of every project.
#[derive(Debug, Clone)]
pub struct GetStageAgentsQuery {
    /// Project id.
    pub project_id: Option<String>,
}

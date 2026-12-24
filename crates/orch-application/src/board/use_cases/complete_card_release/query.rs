//! Query for [`super::handler::CompleteCardReleaseHandler`].

/// Completes production release and closes the card.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CompleteCardReleaseQuery {
    /// Owning project id.
    pub project_id: String,
    /// Card id.
    pub card_id: String,
    /// Optional hotfix postmortem summary body.
    pub postmortem_summary: Option<String>,
}

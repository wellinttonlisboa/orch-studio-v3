//! Query for [`super::handler::UpdateCardRolloutValidationHandler`].

/// Updates or adds a homolog validation checklist row.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UpdateCardRolloutValidationQuery {
    /// Owning project id.
    pub project_id: String,
    /// Card id.
    pub card_id: String,
    /// Existing validation row id (omit when adding custom row).
    pub validation_id: Option<String>,
    /// Kind token when adding a custom row.
    pub kind: Option<String>,
    /// Display code when adding a custom row.
    pub code: Option<String>,
    /// Label when adding a custom row.
    pub label: Option<String>,
    /// New status token.
    pub status: String,
    /// Evidence note.
    pub evidence_note: String,
}

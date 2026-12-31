//! Create an initiative and start planning.

use domain::{Initiative, InitiativeId, InitiativeTitle, WorkspaceId};

use crate::initiative::InitiativeStudio;
use crate::shared::ports::PortError;

/// Creates an initiative.
pub struct CreateInitiativeQuery {
    /// Title. Empty uses the first line of the prompt.
    pub title: String,
    /// Workspace id.
    pub workspace_id: String,
    /// Member projects, producer first.
    pub project_ids: Vec<String>,
    /// Words of the person.
    pub prompt: String,
    /// Planning CLI.
    pub provider_slug: String,
}

/// Creates the initiative and drafts the contract. No child card starts.
pub struct CreateInitiativeHandler<'a> {
    studio: &'a InitiativeStudio,
}

impl<'a> CreateInitiativeHandler<'a> {
    /// Creates the handler.
    #[must_use]
    pub const fn new(studio: &'a InitiativeStudio) -> Self {
        Self { studio }
    }

    /// Creates the initiative.
    pub async fn handle(&self, query: CreateInitiativeQuery) -> Result<Initiative, PortError> {
        let workspace_id = WorkspaceId::new(query.workspace_id).map_err(PortError::rejected)?;
        let workspace = self
            .studio
            .workspaces
            .find(&workspace_id)
            .await?
            .ok_or_else(|| PortError::missing("workspace.not_found", workspace_id.as_str()))?;
        workspace.require_initiative_members(&query.project_ids).map_err(PortError::rejected)?;
        let title = if query.title.trim().is_empty() {
            InitiativeTitle::from_prompt(&query.prompt).map_err(PortError::rejected)?
        } else {
            InitiativeTitle::new(query.title).map_err(PortError::rejected)?
        };
        let sequence = self.studio.initiatives.next_sequence().await?;
        let id = InitiativeId::from_sequence(sequence).map_err(PortError::rejected)?;
        let initiative = Initiative::create(
            id,
            title,
            workspace.id().as_str(),
            query.project_ids,
            query.prompt,
            query.provider_slug,
            self.studio.clock.unix_millis(),
        )
        .map_err(PortError::rejected)?;
        self.studio.initiatives.save(&initiative).await?;
        self.studio.tell().await;
        self.studio.draft_contract(initiative).await
    }
}

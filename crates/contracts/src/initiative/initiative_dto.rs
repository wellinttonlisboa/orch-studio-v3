//! Initiative transport contract.

use domain::Initiative;
use serde::{Deserialize, Serialize};
use specta::Type;

use super::{
    ChangesetEntryDto, ChildCardDto, ContractCheckDto, InitiativeNoteDto, SharedContractDto,
};

/// One initiative on the wire.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct InitiativeDto {
    /// Id.
    pub id: String,
    /// Title.
    pub title: String,
    /// Workspace.
    pub workspace_id: String,
    /// Member projects, producer first.
    pub project_ids: Vec<String>,
    /// Prompt.
    pub prompt: String,
    /// Status token.
    pub status: String,
    /// Shared contract artifacts.
    pub contracts: Vec<SharedContractDto>,
    /// Checks.
    pub checks: Vec<ContractCheckDto>,
    /// Child cards.
    pub children: Vec<ChildCardDto>,
    /// Linked changeset.
    pub changeset: Vec<ChangesetEntryDto>,
    /// Last feedback.
    pub feedback: Option<String>,
    /// Planning CLI.
    pub provider_slug: String,
    /// Created at.
    #[specta(type = f64)]
    pub created_at_unix_ms: u64,
    /// Approved at.
    #[specta(type = Option<f64>)]
    pub approved_at_unix_ms: Option<u64>,
    /// Registry commit.
    pub registry_commit: Option<String>,
    /// How many child cards are done.
    pub repos_done: u32,
    /// Current wave.
    pub current_wave: u32,
    /// Recorded facts, oldest first.
    pub notes: Vec<InitiativeNoteDto>,
}

impl From<&Initiative> for InitiativeDto {
    fn from(value: &Initiative) -> Self {
        Self {
            id: value.id().as_str().to_owned(),
            title: value.title().to_owned(),
            workspace_id: value.workspace_id().to_owned(),
            project_ids: value.project_ids().to_vec(),
            prompt: value.prompt().to_owned(),
            status: value.status().as_str().to_owned(),
            contracts: value.contracts().iter().map(SharedContractDto::from).collect(),
            checks: value.checks().iter().map(ContractCheckDto::from).collect(),
            children: value.children().iter().map(ChildCardDto::from).collect(),
            changeset: value.changeset().entries().iter().map(ChangesetEntryDto::from).collect(),
            feedback: value.feedback().map(str::to_owned),
            provider_slug: value.provider_slug().to_owned(),
            created_at_unix_ms: value.created_at_unix_ms(),
            approved_at_unix_ms: value.approved_at_unix_ms(),
            registry_commit: value.registry_commit().map(str::to_owned),
            repos_done: value.repos_done() as u32,
            current_wave: value.current_wave(),
            notes: value.notes().iter().map(InitiativeNoteDto::from).collect(),
        }
    }
}

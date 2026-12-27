//! [`CardBranches`].

use domain::{AgentRunOwner, CardId, CardWorktreeSpec, CommitMessage, OutgoingFile, ProjectId};

use super::project_host::{HostedRepository, ProjectHost};
use crate::agent_run::ports::AgentRunRegistry;
use crate::merge_request::ports::FolderChanges;
use crate::shared::ports::PortError;
use crate::worktree::services::CardFolder;

const AGENT_WORKING: &str = "merge_request.agent_working";
const BRANCH_ELSEWHERE: &str = "merge_request.branch_elsewhere";

/// The branch of a card, and where it is.
#[derive(Debug, Clone)]
pub struct CardBranch {
    /// Its project.
    pub project_id: ProjectId,
    /// Its card.
    pub card_id: CardId,
    /// The branch and the one it goes to.
    pub spec: CardWorktreeSpec,
    /// The repository.
    pub repository: HostedRepository,
    /// Folder where the branch is open.
    pub folder: Option<String>,
}

/// Works on the branch of a card for the person, but never while an agent does.
#[derive(Clone, Copy)]
pub struct CardBranches<'a> {
    /// Server of the project.
    pub host: ProjectHost<'a>,
    /// Folders of the cards.
    pub folders: CardFolder<'a>,
    /// What is in no commit.
    pub changes: &'a dyn FolderChanges,
    /// Agents at work.
    pub runs: &'a dyn AgentRunRegistry,
}

impl CardBranch {
    /// The folder, for what needs one.
    pub fn open_folder(&self) -> Result<&str, PortError> {
        self.folder.as_deref().ok_or_else(|| PortError::Refused {
            code: BRANCH_ELSEWHERE,
            subject: self.spec.branch_name().as_str().to_owned(),
        })
    }
}

impl CardBranches<'_> {
    /// Finds the branch of a card.
    pub async fn find(&self, project_id: &str, card_id: &str) -> Result<CardBranch, PortError> {
        let project_id = ProjectId::new(project_id).map_err(PortError::rejected)?;
        let card_id = CardId::new(card_id).map_err(PortError::rejected)?;
        let spec = self
            .folders
            .specs
            .find_by_card(&project_id, &card_id)
            .await?
            .ok_or_else(|| PortError::missing("worktree.plan_not_found", ""))?;
        let repository = self.host.repository(&project_id).await?;
        let folder = self.folders.with_branch(&repository.folder, &spec).await;
        Ok(CardBranch { project_id, card_id, spec, repository, folder })
    }

    /// Refuses while an agent works on the card: it would take a half of its work.
    pub async fn ensure_quiet(&self, branch: &CardBranch) -> Result<(), PortError> {
        let owner = AgentRunOwner::Card(branch.card_id.clone());
        match self.runs.active(&branch.project_id, &owner).await? {
            Some(_) => Err(PortError::Refused { code: AGENT_WORKING, subject: String::new() }),
            None => Ok(()),
        }
    }

    /// Makes a commit of the files with these paths. One that did not change is refused.
    pub async fn commit(
        &self,
        branch: &CardBranch,
        paths: &[String],
        message: &CommitMessage,
    ) -> Result<(), PortError> {
        let folder = branch.open_folder()?;
        let changed = self.changes.files(folder).await?;
        let files: Vec<OutgoingFile> =
            changed.into_iter().filter(|own| paths.contains(&own.path)).collect();
        if let Some(gone) = paths.iter().find(|path| !files.iter().any(|own| own.path == **path)) {
            return Err(PortError::invalid("merge_request.file_not_changed", gone));
        }
        if files.is_empty() {
            return Err(PortError::invalid("merge_request.no_files", ""));
        }
        self.changes.commit(folder, &files, message).await
    }

    /// Sends the branch, from the folder where it is.
    pub async fn send(&self, branch: &CardBranch) -> Result<(), PortError> {
        let HostedRepository { folder, remote, .. } = &branch.repository;
        let folder = branch.folder.as_ref().unwrap_or(folder);
        self.host.git.send(folder, remote, branch.spec.branch_name()).await
    }
}

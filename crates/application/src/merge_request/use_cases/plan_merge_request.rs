//! [`PlanMergeRequestHandler`].

use std::path::Path;

use domain::{CardId, CardWorktreeSpec, GitBranchName, ProjectId};

use super::get_card_merge_request::CardMergeRequestQuery;
use crate::merge_request::ports::OutgoingBranch;
use crate::merge_request::services::{HostedRepository, ProjectHost};
use crate::shared::ports::PortError;
use crate::worktree::ports::{CardWorktreeGitSync, CardWorktreeSpecRepository};

/// What would go in the merge request of a card.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MergeRequestPlan {
    /// Branch of the card.
    pub source: GitBranchName,
    /// Branch it goes to.
    pub target: GitBranchName,
    /// What the branch has. None when it does not exist yet.
    pub outgoing: Option<OutgoingBranch>,
    /// Files with changes that are in no commit, and stay behind.
    pub uncommitted_files: usize,
}

/// Tells what would go in the merge request of a card. It changes nothing.
#[derive(Clone, Copy)]
pub struct PlanMergeRequestHandler<'a> {
    host: ProjectHost<'a>,
    specs: &'a dyn CardWorktreeSpecRepository,
    folders: &'a dyn CardWorktreeGitSync,
}

impl<'a> PlanMergeRequestHandler<'a> {
    /// Creates the handler.
    #[must_use]
    pub const fn new(
        host: ProjectHost<'a>,
        specs: &'a dyn CardWorktreeSpecRepository,
        folders: &'a dyn CardWorktreeGitSync,
    ) -> Self {
        Self { host, specs, folders }
    }

    /// Runs the use case.
    pub async fn handle(
        &self,
        query: CardMergeRequestQuery,
    ) -> Result<MergeRequestPlan, PortError> {
        let project_id = ProjectId::new(query.project_id).map_err(PortError::rejected)?;
        let card_id = CardId::new(query.card_id).map_err(PortError::rejected)?;
        let spec = self
            .specs
            .find_by_card(&project_id, &card_id)
            .await?
            .ok_or_else(|| PortError::missing("worktree.plan_not_found", ""))?;
        let repository = self.host.repository(&project_id).await?;
        let (source, target) = (spec.branch_name(), spec.base_branch());
        let HostedRepository { folder, remote, .. } = &repository;
        let outgoing = self.host.git.outgoing(folder, remote, source, target).await?;
        let uncommitted_files = match self.folder(&repository, &spec).await {
            Some(own) => self.folders.list_dirty_files(&own).await?.len(),
            None => 0,
        };
        let (source, target) = (source.clone(), target.clone());
        Ok(MergeRequestPlan { source, target, outgoing, uncommitted_files })
    }

    /// Where the branch of the card is being worked on, if anywhere.
    pub(super) async fn folder(
        &self,
        repository: &HostedRepository,
        spec: &CardWorktreeSpec,
    ) -> Option<String> {
        let own = Path::new(&repository.folder).join(spec.worktree_path());
        for folder in [own.to_string_lossy().into_owned(), repository.folder.clone()] {
            let branch = self.host.git.current_branch(&folder).await;
            if branch.as_deref() == Some(spec.branch_name().as_str()) {
                return Some(folder);
            }
        }
        None
    }
}

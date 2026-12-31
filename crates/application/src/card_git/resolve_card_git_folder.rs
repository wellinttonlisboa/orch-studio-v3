//! Resolves the card worktree folder and refuses the main checkout.

use std::path::Path;

use domain::{CardGitPath, CardId, CardWorktreeSpec, ProjectId};

use crate::board::ports::BoardRepository;
use crate::project::ports::{AdditionalRootRepository, ProjectRepository};
use crate::shared::ports::PortError;
use crate::worktree::ports::{CardWorktreeGit, CardWorktreeSpecRepository};

/// Open card worktree that git actions may touch.
#[derive(Debug, Clone)]
pub struct CardGitFolder {
    /// Project.
    pub project_id: ProjectId,
    /// Card.
    pub card_id: CardId,
    /// Short human id.
    pub human_id: String,
    /// Spec of the worktree.
    pub spec: CardWorktreeSpec,
    /// Absolute project folder.
    pub project_root: String,
    /// Absolute worktree folder.
    pub worktree: String,
}

/// Finds the worktree of a card. Never returns the person's main checkout.
#[derive(Clone, Copy)]
pub struct CardGitFolders<'a> {
    /// Projects.
    pub projects: &'a dyn ProjectRepository,
    /// Boards.
    pub boards: &'a dyn BoardRepository,
    /// Worktree specs.
    pub specs: &'a dyn CardWorktreeSpecRepository,
    /// Worktree git.
    pub git: &'a dyn CardWorktreeGit,
    /// Additional roots of the project.
    pub additional_roots: &'a dyn AdditionalRootRepository,
}

impl CardGitFolders<'_> {
    /// Opens the worktree of a card.
    pub async fn open(&self, project_id: &str, card_id: &str) -> Result<CardGitFolder, PortError> {
        let project_id = ProjectId::new(project_id).map_err(PortError::rejected)?;
        let project = self
            .projects
            .find_by_id(&project_id)
            .await?
            .ok_or_else(|| PortError::missing("project.not_found", ""))?;
        let card_id = CardId::new(card_id).map_err(PortError::rejected)?;
        let board = self.boards.load(&project_id).await?;
        let card = board.card(&card_id).ok_or_else(|| PortError::missing("card.not_found", ""))?;
        let spec = self
            .specs
            .find_by_card(&project_id, &card_id)
            .await?
            .ok_or_else(|| PortError::missing("worktree.plan_not_found", ""))?;
        let project_root = project.path().as_str().to_owned();
        let worktree =
            Path::new(&project_root).join(spec.worktree_path()).to_string_lossy().into_owned();
        if same_folder(&worktree, &project_root) {
            return Err(PortError::rejected(domain::GitError::MainCheckout));
        }
        if !self.git.is_worktree(&worktree).await {
            return Err(PortError::rejected(domain::GitError::WorktreeMissing));
        }
        if let Some(branch) = self.git.current_branch(&worktree).await
            && branch != spec.branch_name().as_str()
        {
            return Err(PortError::rejected(domain::GitError::BranchOwnedByCard));
        }
        Ok(CardGitFolder {
            project_id,
            card_id,
            human_id: card.display_id().to_owned(),
            spec,
            project_root,
            worktree,
        })
    }

    /// Refuses paths that leave the worktree or land in a read-only additional root.
    pub async fn guard_paths(
        &self,
        folder: &CardGitFolder,
        paths: &[CardGitPath],
    ) -> Result<(), PortError> {
        let roots = self
            .additional_roots
            .list(
                &domain::ProjectPath::new(folder.project_root.clone())
                    .map_err(PortError::rejected)?,
            )
            .await?;
        for path in paths {
            let absolute = Path::new(&folder.worktree).join(path.as_str());
            if !is_inside(&absolute, Path::new(&folder.worktree)) {
                return Err(PortError::invalid("git.invalid_path", path.as_str()));
            }
            for root in &roots {
                if !root.may_write() && is_inside(&absolute, Path::new(root.path())) {
                    return Err(PortError::rejected(domain::GitError::AdditionalRootReadOnly(
                        root.path().to_owned(),
                    )));
                }
            }
        }
        Ok(())
    }
}

fn same_folder(left: &str, right: &str) -> bool {
    Path::new(left) == Path::new(right)
}

fn is_inside(path: &Path, root: &Path) -> bool {
    path.starts_with(root)
}

//! [`CardFolder`].

use std::path::Path;

use domain::{CardId, CardStage, CardWorktreeSpec, Project, ProjectId};

use crate::shared::ports::PortError;
use crate::worktree::ports::{CardWorktreeGit, CardWorktreeSpecRepository};
use crate::worktree::use_cases::materialize_card_worktree::{
    MaterializeCardWorktreeHandler, MaterializeCardWorktreeQuery,
};

/// Finds where the work of a card is done, so that it stays in the branch of the card.
#[derive(Clone, Copy)]
pub struct CardFolder<'a> {
    /// Branches and folders of the cards.
    pub specs: &'a dyn CardWorktreeSpecRepository,
    /// Folders of the cards.
    pub git: &'a dyn CardWorktreeGit,
    /// Makes the folder of a card.
    pub making: MaterializeCardWorktreeHandler<'a>,
}

fn absolute(root: &str, spec: &CardWorktreeSpec) -> String {
    Path::new(root).join(spec.worktree_path()).to_string_lossy().into_owned()
}

impl CardFolder<'_> {
    /// Folder that has the branch of a card now: the one of the card or, when the person opened
    /// the branch there, the one of the project.
    pub async fn with_branch(&self, root: &str, spec: &CardWorktreeSpec) -> Option<String> {
        for folder in [absolute(root, spec), root.to_owned()] {
            if self.git.current_branch(&folder).await.as_deref()
                == Some(spec.branch_name().as_str())
            {
                return Some(folder);
            }
        }
        None
    }

    /// Where an agent works on a card. From the implementation on the card has a folder of its
    /// own, that is made here when it is missing. A project without a commit has only one folder.
    pub async fn for_agent(
        &self,
        project: &Project,
        card_id: &CardId,
        stage: CardStage,
    ) -> Result<String, PortError> {
        let root = project.path().as_str();
        let project_id: &ProjectId = project.id();
        let Some(spec) = self.specs.find_by_card(project_id, card_id).await? else {
            return Ok(root.to_owned());
        };
        if let Some(folder) = self.with_branch(root, &spec).await {
            return self.inside(root, folder).await;
        }
        let own = absolute(root, &spec);
        // It may be in the middle of a rebase, or in a branch that the person picked.
        if self.git.is_worktree(&own).await {
            return self.inside(root, own).await;
        }
        if stage < CardStage::Implement || self.git.head_commit(root).await.is_err() {
            return Ok(root.to_owned());
        }
        let query = MaterializeCardWorktreeQuery {
            project_id: project_id.as_str().to_owned(),
            card_id: card_id.as_str().to_owned(),
        };
        self.making.handle(query).await?;
        self.inside(root, own).await
    }

    /// A project may be a folder inside of its repository. The worktree has the whole repository.
    async fn inside(&self, root: &str, folder: String) -> Result<String, PortError> {
        if folder == root {
            return Ok(folder);
        }
        let place = self.git.place_in_repository(root).await?;
        let own = Path::new(&folder).join(place);
        Ok(own.to_string_lossy().trim_end_matches('/').to_owned())
    }
}

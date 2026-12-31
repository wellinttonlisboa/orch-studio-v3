//! Regression tests for [`super::RemoveCardWorktreeHandler`].

use std::sync::Arc;

use domain::{CardId, CardWorktree, Project, ProjectId, ProjectPath};

use super::RemoveCardWorktreeHandler;
use super::RemoveCardWorktreeQuery;
use crate::project::ports::ProjectRepository;
use crate::shared::ports::PortError;
use crate::worktree::ports::{CardWorktreeGit, WorktreeMetadataRepository};

struct TestProjects {
    project: Project,
}

#[async_trait::async_trait]
impl ProjectRepository for TestProjects {
    async fn list(&self) -> Result<Vec<Project>, PortError> {
        Ok(vec![self.project.clone()])
    }

    async fn find_by_id(&self, id: &ProjectId) -> Result<Option<Project>, PortError> {
        Ok((id == self.project.id()).then(|| self.project.clone()))
    }

    async fn save(&self, _project: &Project) -> Result<(), PortError> {
        Ok(())
    }

    async fn remove(&self, _id: &ProjectId) -> Result<(), PortError> {
        Ok(())
    }
}

struct TestWorktrees {
    worktree: CardWorktree,
}

#[async_trait::async_trait]
impl WorktreeMetadataRepository for TestWorktrees {
    async fn list(&self, _project_id: &ProjectId) -> Result<Vec<CardWorktree>, PortError> {
        Ok(vec![self.worktree.clone()])
    }

    async fn find_by_card(
        &self,
        _project_id: &ProjectId,
        card_id: &CardId,
    ) -> Result<Option<CardWorktree>, PortError> {
        Ok((card_id == self.worktree.card_id()).then(|| self.worktree.clone()))
    }

    async fn save(&self, _project_id: &ProjectId, _item: &CardWorktree) -> Result<(), PortError> {
        Ok(())
    }

    async fn delete(&self, _project_id: &ProjectId, _card_id: &CardId) -> Result<(), PortError> {
        Ok(())
    }
}

struct RecordingGit {
    dirty_path: Arc<std::sync::Mutex<Option<String>>>,
}

#[async_trait::async_trait]
impl CardWorktreeGit for RecordingGit {
    async fn add_worktree(
        &self,
        _repo_root: &ProjectPath,
        _worktree_path: &str,
        _branch: &str,
    ) -> Result<String, PortError> {
        Ok(String::new())
    }

    async fn head_commit(&self, _worktree_abs: &str) -> Result<String, PortError> {
        Ok("abc".into())
    }

    async fn is_worktree(&self, _worktree_abs: &str) -> bool {
        true
    }

    async fn current_branch(&self, _worktree_abs: &str) -> Option<String> {
        None
    }

    async fn place_in_repository(&self, _folder: &str) -> Result<String, PortError> {
        Ok(String::new())
    }

    async fn is_dirty(&self, worktree_abs: &str) -> Result<bool, PortError> {
        *self.dirty_path.lock().expect("lock") = Some(worktree_abs.to_owned());
        Ok(true)
    }

    async fn remove_worktree(
        &self,
        _repo_root: &ProjectPath,
        _worktree_rel: &str,
        _force: bool,
    ) -> Result<(), PortError> {
        Ok(())
    }

    async fn line_counts(
        &self,
        _worktree_path: &str,
        _base: &str,
    ) -> Result<(u32, u32), PortError> {
        Ok((0, 0))
    }

    async fn branch_merged_into(
        &self,
        _repo_root: &ProjectPath,
        _branch: &str,
        _base: &str,
    ) -> Result<bool, PortError> {
        Ok(false)
    }
}

#[tokio::test]
async fn refuses_dirty_removal_using_project_absolute_path() {
    let project_id = ProjectId::new("proj").expect("id");
    let card_id = CardId::new("card-a").expect("id");
    let project = Project::with_default_catalog(
        project_id.clone(),
        domain::DisplayName::new("Demo").expect("name"),
        ProjectPath::new("/tmp/code-studio-project").expect("path"),
    )
    .expect("project");
    let worktree =
        CardWorktree::new(card_id.clone(), "code/card-a", ".code/worktrees/card-a", "abc", true)
            .expect("wt");
    let dirty_path = Arc::new(std::sync::Mutex::new(None));
    let projects = TestProjects { project };
    let worktrees = TestWorktrees { worktree };
    let git = RecordingGit { dirty_path: Arc::clone(&dirty_path) };
    let handler = RemoveCardWorktreeHandler::new(&projects, &worktrees, &git);
    let err = handler
        .handle(RemoveCardWorktreeQuery {
            project_id: project_id.as_str().to_owned(),
            card_id: card_id.as_str().to_owned(),
            force: false,
        })
        .await
        .expect_err("dirty");
    assert!(err.to_string().starts_with("worktree.has_changes"));
    let probed = dirty_path.lock().expect("lock").clone().expect("probed");
    assert_eq!(probed, "/tmp/code-studio-project/.code/worktrees/card-a");
}

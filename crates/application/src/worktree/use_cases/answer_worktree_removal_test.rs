//! Tests for [`super::AnswerWorktreeRemovalHandler`].

use std::sync::Mutex;

use domain::{
    ActivityEventKind, CardId, CardWorktree, DisplayName, Project, ProjectId, ProjectPath,
    WorktreeRemovalAsk, WorktreeRemovalReason,
};

use super::{AnswerWorktreeRemovalCommand, AnswerWorktreeRemovalHandler};
use crate::activity::ports::ActivitySink;
use crate::project::ports::ProjectRepository;
use crate::shared::ports::PortError;
use crate::worktree::ports::{
    CardWorktreeGit, WorktreeMetadataRepository, WorktreeRemovalAskRepository,
};

struct TestProjects(Project);

#[async_trait::async_trait]
impl ProjectRepository for TestProjects {
    async fn list(&self) -> Result<Vec<Project>, PortError> {
        Ok(vec![self.0.clone()])
    }

    async fn find_by_id(&self, id: &ProjectId) -> Result<Option<Project>, PortError> {
        Ok((id == self.0.id()).then(|| self.0.clone()))
    }

    async fn save(&self, _project: &Project) -> Result<(), PortError> {
        Ok(())
    }

    async fn remove(&self, _id: &ProjectId) -> Result<(), PortError> {
        Ok(())
    }
}

struct TestWorktrees {
    worktree: Mutex<Option<CardWorktree>>,
}

#[async_trait::async_trait]
impl WorktreeMetadataRepository for TestWorktrees {
    async fn list(&self, _project_id: &ProjectId) -> Result<Vec<CardWorktree>, PortError> {
        Ok(self.worktree.lock().expect("lock").clone().into_iter().collect())
    }

    async fn find_by_card(
        &self,
        _project_id: &ProjectId,
        card_id: &CardId,
    ) -> Result<Option<CardWorktree>, PortError> {
        Ok(self.worktree.lock().expect("lock").clone().filter(|item| item.card_id() == card_id))
    }

    async fn save(&self, _project_id: &ProjectId, item: &CardWorktree) -> Result<(), PortError> {
        *self.worktree.lock().expect("lock") = Some(item.clone());
        Ok(())
    }

    async fn delete(&self, _project_id: &ProjectId, _card_id: &CardId) -> Result<(), PortError> {
        *self.worktree.lock().expect("lock") = None;
        Ok(())
    }
}

struct TestGit {
    dirty: bool,
    removed: Mutex<bool>,
}

#[async_trait::async_trait]
impl CardWorktreeGit for TestGit {
    async fn add_worktree(
        &self,
        _repo_root: &ProjectPath,
        _worktree_path: &str,
        _branch: &str,
    ) -> Result<String, PortError> {
        Ok(String::new())
    }

    async fn head_commit(&self, _worktree_path: &str) -> Result<String, PortError> {
        Ok("abc".into())
    }

    async fn is_worktree(&self, _worktree_path: &str) -> bool {
        true
    }

    async fn current_branch(&self, _worktree_path: &str) -> Option<String> {
        None
    }

    async fn place_in_repository(&self, _folder: &str) -> Result<String, PortError> {
        Ok(String::new())
    }

    async fn is_dirty(&self, _worktree_path: &str) -> Result<bool, PortError> {
        Ok(self.dirty)
    }

    async fn remove_worktree(
        &self,
        _repo_root: &ProjectPath,
        _worktree_path: &str,
        _force: bool,
    ) -> Result<(), PortError> {
        *self.removed.lock().expect("lock") = true;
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
        Ok(true)
    }
}

struct TestAsks {
    ask: Mutex<Option<WorktreeRemovalAsk>>,
    kept: Mutex<bool>,
}

#[async_trait::async_trait]
impl WorktreeRemovalAskRepository for TestAsks {
    async fn list(&self, _project_id: &ProjectId) -> Result<Vec<WorktreeRemovalAsk>, PortError> {
        if *self.kept.lock().expect("lock") {
            return Ok(vec![]);
        }
        Ok(self.ask.lock().expect("lock").clone().into_iter().collect())
    }

    async fn find(
        &self,
        _project_id: &ProjectId,
        _card_id: &CardId,
    ) -> Result<Option<WorktreeRemovalAsk>, PortError> {
        if *self.kept.lock().expect("lock") {
            return Ok(None);
        }
        Ok(self.ask.lock().expect("lock").clone())
    }

    async fn save(&self, ask: &WorktreeRemovalAsk) -> Result<(), PortError> {
        *self.ask.lock().expect("lock") = Some(ask.clone());
        Ok(())
    }

    async fn delete(&self, _project_id: &ProjectId, _card_id: &CardId) -> Result<(), PortError> {
        *self.ask.lock().expect("lock") = None;
        *self.kept.lock().expect("lock") = false;
        Ok(())
    }

    async fn keep(&self, _project_id: &ProjectId, _card_id: &CardId) -> Result<(), PortError> {
        *self.kept.lock().expect("lock") = true;
        Ok(())
    }

    async fn is_settled(
        &self,
        _project_id: &ProjectId,
        _card_id: &CardId,
    ) -> Result<bool, PortError> {
        Ok(*self.kept.lock().expect("lock") || self.ask.lock().expect("lock").is_some())
    }
}

struct SilentActivity;

#[async_trait::async_trait]
impl ActivitySink for SilentActivity {
    async fn tell(&self, _kind: ActivityEventKind) -> Result<(), PortError> {
        Ok(())
    }
}

fn world(dirty: bool) -> (TestProjects, TestWorktrees, TestGit, TestAsks, SilentActivity) {
    let project_id = ProjectId::new("proj").expect("id");
    let card_id = CardId::new("card-a").expect("id");
    let project = Project::with_default_catalog(
        project_id,
        DisplayName::new("Demo").expect("name"),
        ProjectPath::new("/tmp/code-studio-project").expect("path"),
    )
    .expect("project");
    let worktree =
        CardWorktree::new(card_id, "card/de-1-title", ".code/worktrees/card-de-1", "abc", true)
            .expect("wt");
    let ask = WorktreeRemovalAsk::new(
        "proj",
        "card-a",
        "DE-1",
        "card/de-1-title",
        ".code/worktrees/card-de-1",
        dirty,
        WorktreeRemovalReason::Merged,
    );
    (
        TestProjects(project),
        TestWorktrees { worktree: Mutex::new(Some(worktree)) },
        TestGit { dirty, removed: Mutex::new(false) },
        TestAsks { ask: Mutex::new(Some(ask)), kept: Mutex::new(false) },
        SilentActivity,
    )
}

#[tokio::test]
async fn keep_leaves_the_folder_and_settles_the_ask() {
    let (projects, worktrees, git, asks, activity) = world(false);
    let handler = AnswerWorktreeRemovalHandler::new(&projects, &worktrees, &git, &asks, &activity);
    handler
        .handle(AnswerWorktreeRemovalCommand {
            project_id: "proj".into(),
            card_id: "card-a".into(),
            choice: "keep".into(),
            force: false,
        })
        .await
        .expect("keep");
    assert!(!*git.removed.lock().expect("lock"));
    assert!(worktrees.worktree.lock().expect("lock").is_some());
    let project_id = ProjectId::new("proj").expect("id");
    assert!(asks.list(&project_id).await.expect("list").is_empty());
    assert!(
        asks.is_settled(&project_id, &CardId::new("card-a").expect("id")).await.expect("settled")
    );
}

#[tokio::test]
async fn dirty_remove_without_force_is_refused() {
    let (projects, worktrees, git, asks, activity) = world(true);
    let handler = AnswerWorktreeRemovalHandler::new(&projects, &worktrees, &git, &asks, &activity);
    let err = handler
        .handle(AnswerWorktreeRemovalCommand {
            project_id: "proj".into(),
            card_id: "card-a".into(),
            choice: "remove".into(),
            force: false,
        })
        .await
        .expect_err("dirty");
    assert!(err.to_string().starts_with("worktree.has_changes"));
    assert!(!*git.removed.lock().expect("lock"));
    assert!(worktrees.worktree.lock().expect("lock").is_some());
    let project_id = ProjectId::new("proj").expect("id");
    assert_eq!(asks.list(&project_id).await.expect("list").len(), 1);
}

#[tokio::test]
async fn dirty_remove_with_force_clears_the_ask() {
    let (projects, worktrees, git, asks, activity) = world(true);
    let handler = AnswerWorktreeRemovalHandler::new(&projects, &worktrees, &git, &asks, &activity);
    handler
        .handle(AnswerWorktreeRemovalCommand {
            project_id: "proj".into(),
            card_id: "card-a".into(),
            choice: "remove".into(),
            force: true,
        })
        .await
        .expect("remove");
    assert!(*git.removed.lock().expect("lock"));
    assert!(worktrees.worktree.lock().expect("lock").is_none());
    let project_id = ProjectId::new("proj").expect("id");
    assert!(asks.list(&project_id).await.expect("list").is_empty());
}

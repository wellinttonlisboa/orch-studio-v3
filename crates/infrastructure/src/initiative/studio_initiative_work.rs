//! [`StudioInitiativeWork`].

use std::path::Path;
use std::process::Stdio;
use std::sync::Arc;

use application::activity::ports::ActivitySink;
use application::agent_run::ports::{AgentRunExecutor, AgentRunRegistry, NewAgentRun};
use application::board::ports::BoardRepository;
use application::board::use_cases::create_card::{CreateCardHandler, CreateCardQuery};
use application::board::use_cases::delete_card::{DeleteCardHandler, DeleteCardQuery};
use application::git::ports::GitWorkspaceInspector;
use application::initiative::ports::InitiativeWork;
use application::issue::ports::CardIssueRepository;
use application::project::ports::{ProjectConfigReader, ProjectRepository};
use application::shared::ports::{Clock, PortError};
use application::worktree::ports::{
    CardWorktreeClone, CardWorktreeGit, CardWorktreeGitSync, CardWorktreeSpecRepository,
    WorktreeMetadataRepository, WorktreeSettingsRepository,
};
use application::worktree::provision_card_worktree_deps::ProvisionCardWorktreeDeps;
use application::worktree::use_cases::provision_card_worktree::{
    ProvisionCardWorktreeHandler, ProvisionCardWorktreeQuery,
};
use application::worktree::use_cases::remove_card_worktree::{
    RemoveCardWorktreeHandler, RemoveCardWorktreeQuery,
};
use async_trait::async_trait;
use domain::{
    AdditionalRoot, AgentExecutionSettings, AgentMemory, AgentRunId, AgentRunOwner, AgentRunStatus,
    AgentTask, CardId, CardStage, PermissionCeiling, ProjectId,
};
use tokio::process::Command;

/// Cards, worktrees, and runs of an initiative, through the same ports as the rest of the studio.
pub struct StudioInitiativeWork {
    /// Projects.
    pub projects: Arc<dyn ProjectRepository>,
    /// Boards.
    pub boards: Arc<dyn BoardRepository>,
    /// Clock.
    pub clock: Arc<dyn Clock>,
    /// Project config.
    pub config: Arc<dyn ProjectConfigReader>,
    /// Git inspection.
    pub git_inspector: Arc<dyn GitWorkspaceInspector>,
    /// Worktree specs.
    pub specs: Arc<dyn CardWorktreeSpecRepository>,
    /// Worktree metadata.
    pub worktrees: Arc<dyn WorktreeMetadataRepository>,
    /// Git worktrees.
    pub git: Arc<dyn CardWorktreeGit>,
    /// Git sync.
    pub git_sync: Arc<dyn CardWorktreeGitSync>,
    /// Worktree settings of the project.
    pub settings: Arc<dyn WorktreeSettingsRepository>,
    /// Copy-on-write clone of heavy folders.
    pub clone: Arc<dyn CardWorktreeClone>,
    /// Activity bus.
    pub activity: Arc<dyn ActivitySink>,
    /// Agent runs.
    pub executor: Arc<dyn AgentRunExecutor>,
    /// Live runs.
    pub runs: Arc<dyn AgentRunRegistry>,
    /// Card issues.
    pub card_issues: Arc<dyn CardIssueRepository>,
}

#[async_trait]
impl InitiativeWork for StudioInitiativeWork {
    async fn create_card(
        &self,
        project_id: &str,
        title: &str,
        description: &str,
    ) -> Result<String, PortError> {
        let created = CreateCardHandler::new(
            self.projects.as_ref(),
            self.boards.as_ref(),
            self.clock.as_ref(),
        )
        .handle(CreateCardQuery {
            project_id: project_id.to_owned(),
            title: title.to_owned(),
            description: Some(description.to_owned()),
            card_size: None,
            sprint_id: None,
            owner_handle: None,
            label_ids: Vec::new(),
        })
        .await?;
        Ok(created.card.id().as_str().to_owned())
    }

    async fn ensure_worktree(
        &self,
        project_id: &str,
        card_id: &str,
    ) -> Result<(String, String), PortError> {
        let made = ProvisionCardWorktreeHandler::new(ProvisionCardWorktreeDeps {
            projects: self.projects.as_ref(),
            boards: self.boards.as_ref(),
            config: self.config.as_ref(),
            specs: self.specs.as_ref(),
            git_inspector: self.git_inspector.as_ref(),
            worktrees: self.worktrees.as_ref(),
            git: self.git.as_ref(),
            git_sync: self.git_sync.as_ref(),
            settings: self.settings.as_ref(),
            clone: self.clone.as_ref(),
            activity: self.activity.as_ref(),
        })
        .handle(ProvisionCardWorktreeQuery {
            project_id: project_id.to_owned(),
            card_id: card_id.to_owned(),
            base_branch_override: None,
            override_reason: None,
            force_materialize: true,
        })
        .await?;
        let project = self
            .projects
            .find_by_id(&ProjectId::new(project_id).map_err(PortError::rejected)?)
            .await?
            .ok_or_else(|| PortError::missing("project.not_found", project_id))?;
        let path = Path::new(project.path().as_str())
            .join(made.spec.worktree_path())
            .to_string_lossy()
            .into_owned();
        Ok((path, made.spec.branch_name().as_str().to_owned()))
    }

    async fn start_run(
        &self,
        project_id: &str,
        card_id: &str,
        prompt: &str,
        provider_slug: &str,
        extra_roots: Vec<AdditionalRoot>,
    ) -> Result<String, PortError> {
        let project_id = ProjectId::new(project_id).map_err(PortError::rejected)?;
        let card_id = CardId::new(card_id).map_err(PortError::rejected)?;
        let project = self
            .projects
            .find_by_id(&project_id)
            .await?
            .ok_or_else(|| PortError::missing("project.not_found", project_id.as_str()))?;
        let spec = self
            .specs
            .find_by_card(&project_id, &card_id)
            .await?
            .ok_or_else(|| PortError::missing("worktree.plan_not_found", card_id.as_str()))?;
        let working_directory = Path::new(project.path().as_str())
            .join(spec.worktree_path())
            .to_string_lossy()
            .into_owned();
        let mut edit = self.boards.edit(&project_id).await?;
        let card = edit
            .board_mut()
            .card_mut(&card_id)
            .ok_or_else(|| PortError::missing("card.not_found", card_id.as_str()))?;
        card.go_to(CardStage::Implement);
        edit.save().await?;
        let id = self.executor.next_id()?;
        let snapshot = self
            .executor
            .start(NewAgentRun {
                id,
                project_id,
                owner: AgentRunOwner::Card(card_id),
                stage: Some(CardStage::Implement),
                working_directory,
                task: AgentTask {
                    provider_slug: provider_slug.to_owned(),
                    prompt: prompt.to_owned(),
                    settings: AgentExecutionSettings::without_profile(
                        PermissionCeiling::WorkspaceWrite,
                    ),
                    mcp_servers: Vec::new(),
                    images: Vec::new(),
                    memory: AgentMemory::None,
                    additional_roots: extra_roots,
                },
            })
            .await?;
        Ok(snapshot.id().as_str().to_owned())
    }

    async fn stop_run(&self, _project_id: &str, run_id: &str) -> Result<(), PortError> {
        let id = AgentRunId::new(run_id).map_err(PortError::rejected)?;
        self.executor.stop(&id).await
    }

    async fn line_counts(&self, project_id: &str, card_id: &str) -> Result<(u32, u32), PortError> {
        let project_id = ProjectId::new(project_id).map_err(PortError::rejected)?;
        let card_id = CardId::new(card_id).map_err(PortError::rejected)?;
        let project = self
            .projects
            .find_by_id(&project_id)
            .await?
            .ok_or_else(|| PortError::missing("project.not_found", project_id.as_str()))?;
        let spec = self
            .specs
            .find_by_card(&project_id, &card_id)
            .await?
            .ok_or_else(|| PortError::missing("worktree.plan_not_found", card_id.as_str()))?;
        let worktree = Path::new(project.path().as_str()).join(spec.worktree_path());
        let output = Command::new("git")
            .args(["diff", "--numstat", "main"])
            .current_dir(&worktree)
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .output()
            .await
            .map_err(|error| PortError::Io(format!("diff worktree: {error}")))?;
        let text = String::from_utf8_lossy(&output.stdout);
        let mut additions = 0_u32;
        let mut deletions = 0_u32;
        for line in text.lines() {
            let mut parts = line.split('\t');
            let added = parts.next().unwrap_or("0");
            let removed = parts.next().unwrap_or("0");
            additions = additions.saturating_add(added.parse::<u32>().unwrap_or(0));
            deletions = deletions.saturating_add(removed.parse::<u32>().unwrap_or(0));
        }
        Ok((additions, deletions))
    }

    async fn head_commit(&self, project_id: &str, card_id: &str) -> Result<String, PortError> {
        let project_id = ProjectId::new(project_id).map_err(PortError::rejected)?;
        let card_id = CardId::new(card_id).map_err(PortError::rejected)?;
        let project = self
            .projects
            .find_by_id(&project_id)
            .await?
            .ok_or_else(|| PortError::missing("project.not_found", project_id.as_str()))?;
        let spec = self
            .specs
            .find_by_card(&project_id, &card_id)
            .await?
            .ok_or_else(|| PortError::missing("worktree.plan_not_found", card_id.as_str()))?;
        let worktree = Path::new(project.path().as_str()).join(spec.worktree_path());
        let output = Command::new("git")
            .args(["rev-parse", "--short", "HEAD"])
            .current_dir(&worktree)
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .output()
            .await
            .map_err(|error| PortError::Io(format!("head commit: {error}")))?;
        let commit = String::from_utf8_lossy(&output.stdout).trim().to_owned();
        if commit.is_empty() {
            return Err(PortError::Io("head commit".to_owned()));
        }
        Ok(commit)
    }

    async fn card_done(&self, project_id: &str, card_id: &str) -> Result<bool, PortError> {
        let project_id = ProjectId::new(project_id).map_err(PortError::rejected)?;
        let card_id = CardId::new(card_id).map_err(PortError::rejected)?;
        let board = self.boards.load(&project_id).await?;
        if board.card(&card_id).is_some_and(|card| card.stage() == CardStage::Done) {
            return Ok(true);
        }
        let runs = self.runs.list_for_project(&project_id).await?;
        Ok(runs.iter().any(|run| {
            run.card_id() == Some(&card_id) && run.status() == AgentRunStatus::Completed
        }))
    }

    async fn remove_worktree(&self, project_id: &str, card_id: &str) -> Result<(), PortError> {
        let _ = RemoveCardWorktreeHandler::new(
            self.projects.as_ref(),
            self.worktrees.as_ref(),
            self.git.as_ref(),
        )
        .handle(RemoveCardWorktreeQuery {
            project_id: project_id.to_owned(),
            card_id: card_id.to_owned(),
            force: true,
        })
        .await;
        Ok(())
    }

    async fn remove_branch(&self, project_id: &str, branch: &str) -> Result<(), PortError> {
        let project = self
            .projects
            .find_by_id(&ProjectId::new(project_id).map_err(PortError::rejected)?)
            .await?
            .ok_or_else(|| PortError::missing("project.not_found", project_id))?;
        let _ = Command::new("git")
            .args(["branch", "-D", branch])
            .current_dir(project.path().as_str())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status()
            .await;
        Ok(())
    }

    async fn delete_card(&self, project_id: &str, card_id: &str) -> Result<(), PortError> {
        DeleteCardHandler::new(self.boards.as_ref(), self.card_issues.as_ref())
            .handle(DeleteCardQuery {
                project_id: project_id.to_owned(),
                card_id: card_id.to_owned(),
            })
            .await
    }
}

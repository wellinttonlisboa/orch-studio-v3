//! What was chosen about Git: [`GetGitChoicesHandler`] and [`SaveGitChoicesHandler`].

use domain::{
    CardHumanId, CardId, GitChoices, ProjectGitPolicy, ProjectId, ProjectPath, card_prefix_of,
    format_card_branch_name_with_human, resolve_git_policy,
};

use crate::git::ports::GitWorkspaceInspector;
use crate::project::ports::{GitChoicesRepository, ProjectRepository};
use crate::shared::ports::PortError;

/// Which choices.
#[derive(Debug, Clone)]
pub struct GetGitChoicesQuery {
    /// None for the general ones.
    pub project_id: Option<String>,
}

/// What rules in a project.
#[derive(Debug, Clone)]
pub struct GitInEffect {
    /// Its own choices, then the general ones, then what the repository shows.
    pub policy: ProjectGitPolicy,
    /// Name of a branch with these choices.
    pub example_branch: String,
}

/// Choices of a level.
#[derive(Debug, Clone)]
pub struct GetGitChoicesOutput {
    /// What was chosen there.
    pub own: GitChoices,
    /// Only for a project.
    pub in_effect: Option<GitInEffect>,
}

async fn path_of(
    projects: &dyn ProjectRepository,
    project_id: Option<String>,
) -> Result<Option<ProjectPath>, PortError> {
    let Some(raw) = project_id else { return Ok(None) };
    let id = ProjectId::new(raw).map_err(PortError::rejected)?;
    let project = projects.find_by_id(&id).await?;
    let project = project.ok_or_else(|| PortError::missing("project.not_found", ""))?;
    Ok(Some(project.path().clone()))
}

async fn example_human_id(
    projects: &dyn ProjectRepository,
    project_id: Option<String>,
) -> Result<CardHumanId, PortError> {
    let Some(raw) = project_id else {
        return CardHumanId::from_parts("CS", 12).map_err(PortError::rejected);
    };
    let id = ProjectId::new(raw).map_err(PortError::rejected)?;
    let project = projects
        .find_by_id(&id)
        .await?
        .ok_or_else(|| PortError::missing("project.not_found", ""))?;
    let prefix = card_prefix_of(project.display_name().as_str());
    CardHumanId::from_parts(&prefix, 12).map_err(PortError::rejected)
}

/// Reads the choices, and for a project what comes out of them.
pub struct GetGitChoicesHandler<'a> {
    projects: &'a dyn ProjectRepository,
    choices: &'a dyn GitChoicesRepository,
    inspector: &'a dyn GitWorkspaceInspector,
}

impl<'a> GetGitChoicesHandler<'a> {
    /// Creates the handler.
    #[must_use]
    pub const fn new(
        projects: &'a dyn ProjectRepository,
        choices: &'a dyn GitChoicesRepository,
        inspector: &'a dyn GitWorkspaceInspector,
    ) -> Self {
        Self { projects, choices, inspector }
    }

    /// Runs the use case.
    pub async fn handle(
        &self,
        query: GetGitChoicesQuery,
    ) -> Result<GetGitChoicesOutput, PortError> {
        let path = path_of(self.projects, query.project_id.clone()).await?;
        let own = self.choices.load(path.as_ref()).await?;
        let Some(path) = path else { return Ok(GetGitChoicesOutput { own, in_effect: None }) };
        let general = self.choices.load(None).await?;
        let repository = self.inspector.inspect(&path).await?;
        let policy =
            resolve_git_policy(&own, &general, &repository).map_err(PortError::rejected)?;
        let card = CardId::new("card-12").map_err(PortError::rejected)?;
        let human = example_human_id(self.projects, query.project_id).await?;
        let example_branch =
            format_card_branch_name_with_human(&policy, &card, Some(&human), "filter by label")
                .map_err(PortError::rejected)?
                .as_str()
                .to_owned();
        Ok(GetGitChoicesOutput { own, in_effect: Some(GitInEffect { policy, example_branch }) })
    }
}

/// Replaces the choices of a level. A missing one follows the next level again.
#[derive(Debug, Clone)]
pub struct SaveGitChoicesCommand {
    /// None for the general ones.
    pub project_id: Option<String>,
    /// Remote of the branches.
    pub remote: Option<String>,
    /// Branch where the work begins and ends.
    pub base_branch: Option<String>,
    /// Goes before the name of each branch.
    pub branch_prefix: Option<String>,
    /// Shape of the name of a branch.
    pub branch_naming: Option<String>,
}

/// Keeps the choices of a level.
pub struct SaveGitChoicesHandler<'a> {
    projects: &'a dyn ProjectRepository,
    choices: &'a dyn GitChoicesRepository,
}

impl<'a> SaveGitChoicesHandler<'a> {
    /// Creates the handler.
    #[must_use]
    pub const fn new(
        projects: &'a dyn ProjectRepository,
        choices: &'a dyn GitChoicesRepository,
    ) -> Self {
        Self { projects, choices }
    }

    /// Runs the use case.
    pub async fn handle(&self, command: SaveGitChoicesCommand) -> Result<(), PortError> {
        let path = path_of(self.projects, command.project_id).await?;
        let choices = GitChoices {
            remote: command.remote,
            base_branch: command.base_branch,
            branch_prefix: command.branch_prefix,
            branch_naming: command.branch_naming,
        };
        let choices = choices.checked().map_err(PortError::rejected)?;
        self.choices.save(path.as_ref(), &choices).await
    }
}

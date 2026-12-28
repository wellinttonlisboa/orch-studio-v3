//! [`ListProjectOverridesHandler`].

use domain::{
    AttentionChoices, ConversationDefaults, GitChoices, MemoryChoices, Project, StageAgents,
};

use crate::agent_profile::ports::StageAgentsRepository;
use crate::knowledge::ports::MemoryChoicesRepository;
use crate::project::ports::{GitChoicesRepository, ProjectRepository};
use crate::project_action::ports::ProjectActionRepository;
use crate::settings::ports::{AttentionShortcutSettingsRepository, ConversationDefaultsRepository};
use crate::shared::ports::PortError;
use crate::stage_hook::ports::StageHookRepository;
use crate::verification::ports::VerificationGateRepository;

/// What a project does in its own way.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProjectOverrides {
    /// Id of the project.
    pub project_id: String,
    /// Its name.
    pub name: String,
    /// Names of the settings that do not follow the general ones, as `git.remote`.
    pub settings: Vec<String>,
    /// Commands of the repository that wait for a person of this computer.
    pub commands_to_confirm: u32,
}

/// Where the choices of the projects are.
#[derive(Clone, Copy)]
pub struct ProjectOverridesPorts<'a> {
    /// Registered projects.
    pub projects: &'a dyn ProjectRepository,
    /// How conversations begin.
    pub conversations: &'a dyn ConversationDefaultsRepository,
    /// Agents by stage.
    pub stage_agents: &'a dyn StageAgentsRepository,
    /// Choices about Git.
    pub git: &'a dyn GitChoicesRepository,
    /// Notices.
    pub attention: &'a dyn AttentionShortcutSettingsRepository,
    /// Commands around the stages.
    pub hooks: &'a dyn StageHookRepository,
    /// Checks of the stages.
    pub gates: &'a dyn VerificationGateRepository,
    /// Commands that run with one click.
    pub actions: &'a dyn ProjectActionRepository,
    /// What agents are reminded of.
    pub memory: &'a dyn MemoryChoicesRepository,
}

/// Lists what each project does in its own way.
pub struct ListProjectOverridesHandler<'a> {
    ports: ProjectOverridesPorts<'a>,
}

impl<'a> ListProjectOverridesHandler<'a> {
    /// Creates the handler.
    #[must_use]
    pub const fn new(ports: ProjectOverridesPorts<'a>) -> Self {
        Self { ports }
    }

    /// Runs the use case. A project that cannot be read, as one of a disk that is not there, does
    /// not hide the others.
    pub async fn handle(&self) -> Result<Vec<ProjectOverrides>, PortError> {
        let attention = self.ports.attention.load().await?;
        let mut all = Vec::new();
        for project in self.ports.projects.list().await? {
            let notices = attention.attention().projects().get(project.id().as_str());
            if let Ok(own) = self.of(&project, notices.copied().unwrap_or_default()).await {
                all.push(own);
            }
        }
        Ok(all)
    }

    async fn of(
        &self,
        project: &Project,
        notices: AttentionChoices,
    ) -> Result<ProjectOverrides, PortError> {
        let (ports, id) = (&self.ports, project.id());
        let mut settings = Vec::new();
        let mut add = |name: &str, own: bool| {
            if own {
                settings.push(name.to_owned());
            }
        };
        let ConversationDefaults { provider, permission, separate_copy } =
            ports.conversations.load(Some(id)).await?;
        add("conversation.provider", provider.is_some());
        add("conversation.permission", permission.is_some());
        add("conversation.separate_copy", separate_copy.is_some());
        let MemoryChoices { remember, learn, subjects, .. } = ports.memory.load(Some(id)).await?;
        add("memory.remember", remember.is_some());
        add("memory.learn", learn.is_some());
        add("memory.subjects", subjects.is_some());
        let agents: StageAgents = ports.stage_agents.load(Some(id)).await?;
        add("stage.default_provider", agents.default_provider().is_some());
        for stage in agents.choices().keys() {
            add(&format!("stage.{}", stage.as_str()), true);
        }
        let GitChoices { remote, base_branch, branch_prefix, branch_naming, .. } =
            ports.git.load(Some(project.path())).await?;
        add("git.remote", remote.is_some());
        add("git.base_branch", base_branch.is_some());
        add("git.branch_prefix", branch_prefix.is_some());
        add("git.branch_naming", branch_naming.is_some());
        add("notice.needs_you", notices.needs_you.is_some());
        add("notice.gate_failure", notices.gate_failure.is_some());
        add("notice.automation_failure", notices.automation_failure.is_some());
        let hooks = ports.hooks.list(Some(id), None, None).await?;
        let gates = ports.gates.list(id, None).await?;
        let actions = ports.actions.list(id).await?;
        let waiting = hooks.iter().filter(|own| !own.confirmed()).count()
            + gates.iter().filter(|own| !own.confirmed()).count()
            + actions.iter().filter(|own| !own.trusted()).count();
        Ok(ProjectOverrides {
            project_id: id.as_str().to_owned(),
            name: project.display_name().as_str().to_owned(),
            settings,
            commands_to_confirm: u32::try_from(waiting).unwrap_or(u32::MAX),
        })
    }
}

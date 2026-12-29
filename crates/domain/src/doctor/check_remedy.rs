//! [`CheckRemedy`] what solves a check that did not pass.

/// What solves a problem that was found. The app does some by itself, and leads to the others.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum CheckRemedy {
    /// Write the files that a project needs. The ones that exist stay.
    PrepareProject,
    /// Write a first `AGENTS.md`.
    CreateAgentRules,
    /// Write a first constitution.
    CreateConstitution,
    /// Begin a Git repository in the folder.
    CreateRepository,
    /// A person chooses where the work begins and ends.
    ChooseBaseBranch,
    /// A person tells where the folder is now.
    ChooseFolder,
    /// A person corrects the file of the project.
    OpenConfig,
    /// A person corrects the MCP servers.
    OpenMcp,
    /// A person gives the permission that is missing.
    OpenTerminal,
    /// A person installs an agent.
    SeeAgents,
}

impl CheckRemedy {
    /// Whether nothing is asked to a person.
    #[must_use]
    pub const fn is_automatic(self) -> bool {
        matches!(
            self,
            Self::PrepareProject
                | Self::CreateAgentRules
                | Self::CreateConstitution
                | Self::CreateRepository
        )
    }
}

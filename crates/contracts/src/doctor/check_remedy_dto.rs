//! [`CheckRemedyDto`].

use domain::CheckRemedy;
use serde::{Deserialize, Serialize};
use specta::Type;

/// What solves a problem that was found.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "snake_case")]
pub enum CheckRemedyDto {
    /// The app writes the files that a project needs.
    PrepareProject,
    /// The app writes a first `AGENTS.md`.
    CreateAgentRules,
    /// The app writes a first constitution.
    CreateConstitution,
    /// The app begins a Git repository.
    CreateRepository,
    /// A person chooses the branch.
    ChooseBaseBranch,
    /// A person tells where the folder is.
    ChooseFolder,
    /// A person corrects the file of the project.
    OpenConfig,
    /// A person corrects the MCP servers.
    OpenMcp,
    /// A person gives the permission.
    OpenTerminal,
    /// A person installs an agent.
    SeeAgents,
}

impl From<CheckRemedy> for CheckRemedyDto {
    fn from(value: CheckRemedy) -> Self {
        match value {
            CheckRemedy::PrepareProject => Self::PrepareProject,
            CheckRemedy::CreateAgentRules => Self::CreateAgentRules,
            CheckRemedy::CreateConstitution => Self::CreateConstitution,
            CheckRemedy::CreateRepository => Self::CreateRepository,
            CheckRemedy::ChooseBaseBranch => Self::ChooseBaseBranch,
            CheckRemedy::ChooseFolder => Self::ChooseFolder,
            CheckRemedy::OpenConfig => Self::OpenConfig,
            CheckRemedy::OpenMcp => Self::OpenMcp,
            CheckRemedy::OpenTerminal => Self::OpenTerminal,
            CheckRemedy::SeeAgents => Self::SeeAgents,
        }
    }
}

impl From<CheckRemedyDto> for CheckRemedy {
    fn from(value: CheckRemedyDto) -> Self {
        match value {
            CheckRemedyDto::PrepareProject => Self::PrepareProject,
            CheckRemedyDto::CreateAgentRules => Self::CreateAgentRules,
            CheckRemedyDto::CreateConstitution => Self::CreateConstitution,
            CheckRemedyDto::CreateRepository => Self::CreateRepository,
            CheckRemedyDto::ChooseBaseBranch => Self::ChooseBaseBranch,
            CheckRemedyDto::ChooseFolder => Self::ChooseFolder,
            CheckRemedyDto::OpenConfig => Self::OpenConfig,
            CheckRemedyDto::OpenMcp => Self::OpenMcp,
            CheckRemedyDto::OpenTerminal => Self::OpenTerminal,
            CheckRemedyDto::SeeAgents => Self::SeeAgents,
        }
    }
}

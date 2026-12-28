//! How the CLIs of this computer stand.

use application::agent_update::use_cases::{AgentStanding, AgentStandings};
use application::shared::ports::Reason;
use domain::{AgentUpdate, AgentUpdateState};
use serde::{Deserialize, Serialize};
use specta::Type;

/// Why an update did not work.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct AgentUpdateFailureDto {
    /// Stable, translatable code.
    pub code: String,
    /// Name or number that the message mentions, or empty.
    pub subject: String,
}

/// An update that was asked for.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct AgentUpdateDto {
    /// `waiting`, `running`, or `failed`.
    pub state: String,
    /// Only of one that failed.
    pub failure: Option<AgentUpdateFailureDto>,
    /// The end of what its command wrote.
    pub output: Vec<String>,
}

/// How a CLI stands.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct AgentStandingDto {
    /// Slug of the CLI.
    pub kind: String,
    /// `homebrew`, `npm`, `pnpm`, `bun`, `itself`, or `unknown`.
    pub installer: String,
    /// Version of this computer.
    pub installed: Option<String>,
    /// Newest version that this installation can get.
    pub latest: Option<String>,
    /// `up_to_date`, `outdated`, or `unknown`.
    pub standing: String,
    /// The command that updates it.
    pub command: Option<String>,
    /// Whether the app runs it.
    pub updates_here: bool,
    /// How many agents work with it now.
    pub at_work: u32,
    /// The update that was asked for.
    pub update: Option<AgentUpdateDto>,
}

/// How every CLI stands.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct AgentUpdatesDto {
    /// When the versions were asked.
    pub checked_at_unix_ms: Option<u64>,
    /// Only the CLIs that are installed.
    pub agents: Vec<AgentStandingDto>,
}

impl From<AgentUpdate> for AgentUpdateDto {
    fn from(value: AgentUpdate) -> Self {
        let (state, failure) = match value.state() {
            AgentUpdateState::Waiting => ("waiting", None),
            AgentUpdateState::Running => ("running", None),
            AgentUpdateState::Failed(why) => {
                let why = Reason::from_error(why);
                let failure = AgentUpdateFailureDto {
                    code: why.code().to_owned(),
                    subject: why.subject().to_owned(),
                };
                ("failed", Some(failure))
            }
        };
        Self { state: state.to_owned(), failure, output: value.output().to_vec() }
    }
}

impl From<AgentStanding> for AgentStandingDto {
    fn from(value: AgentStanding) -> Self {
        Self {
            kind: value.kind,
            installer: value.installer.to_owned(),
            installed: value.installed,
            latest: value.latest,
            standing: value.standing.as_str().to_owned(),
            command: value.command,
            updates_here: value.updates_here,
            at_work: u32::try_from(value.at_work).unwrap_or(u32::MAX),
            update: value.update.map(Into::into),
        }
    }
}

impl From<AgentStandings> for AgentUpdatesDto {
    fn from(value: AgentStandings) -> Self {
        Self {
            checked_at_unix_ms: value.checked_at_unix_ms,
            agents: value.agents.into_iter().map(Into::into).collect(),
        }
    }
}

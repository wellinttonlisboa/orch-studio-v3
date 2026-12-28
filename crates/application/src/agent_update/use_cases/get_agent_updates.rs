//! [`GetAgentUpdatesHandler`].

use domain::{AgentUpdate, VersionStanding};

use crate::agent_update::AgentUpdatePorts;
use crate::agent_update::installed_agent::InstalledAgent;
use crate::agent_update::ports::ReleaseQuestion;
use crate::shared::ports::PortError;

/// How a CLI stands.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AgentStanding {
    /// Slug of the CLI.
    pub kind: String,
    /// Stable name of what installed it.
    pub installer: &'static str,
    /// Version of this computer.
    pub installed: Option<String>,
    /// Newest version that this installation can get.
    pub latest: Option<String>,
    /// The two compared.
    pub standing: VersionStanding,
    /// What updates it, for people to read.
    pub command: Option<String>,
    /// Whether the app runs the command, or only the person can.
    pub updates_here: bool,
    /// How many agents work with it now.
    pub at_work: usize,
    /// The update that was asked for.
    pub update: Option<AgentUpdate>,
}

/// How every CLI stands.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AgentStandings {
    /// When the oldest of the answers was asked. None when nobody was.
    pub checked_at_unix_ms: Option<u64>,
    /// Only the CLIs that are installed.
    pub agents: Vec<AgentStanding>,
}

/// Tells the version of each CLI, and if there is a newer one.
pub struct GetAgentUpdatesHandler<'a> {
    ports: AgentUpdatePorts<'a>,
}

impl<'a> GetAgentUpdatesHandler<'a> {
    /// Creates the handler.
    #[must_use]
    pub const fn new(ports: AgentUpdatePorts<'a>) -> Self {
        Self { ports }
    }

    /// Runs the use case. With `fresh`, looks at this computer and asks for the versions again.
    pub async fn handle(&self, fresh: bool) -> Result<AgentStandings, PortError> {
        let ports = &self.ports;
        let snapshot = if fresh {
            ports.installed.rescan_installed().await?
        } else {
            ports.installed.list_installed().await?
        };
        let agents = InstalledAgent::all(&snapshot, ports.registry);
        let mut questions = Vec::new();
        for agent in &agents {
            questions.extend(
                agent
                    .latest_version()
                    .map(|source| ReleaseQuestion { executable: agent.executable.clone(), source }),
            );
        }
        let answers = ports.releases.latest(&questions, fresh).await;
        let at_work = ports.at_work().await?;
        let checked_at_unix_ms = answers.iter().map(|own| own.asked_at_unix_ms).min();
        let mut answers = answers.into_iter();
        let agents = agents.into_iter().map(|agent| {
            let answer = agent.latest_version().and_then(|_| answers.next());
            let latest = answer.and_then(|own| own.version);
            let command = agent.command().map(|own| own.to_string());
            AgentStanding {
                installer: agent.installer.as_str(),
                standing: VersionStanding::of(agent.version.as_deref(), latest.as_deref()),
                updates_here: command.is_some(),
                command: command.or_else(|| agent.by_hand().map(str::to_owned)),
                at_work: at_work.iter().filter(|own| **own == agent.kind).count(),
                update: ports.desk.get(&agent.kind),
                installed: agent.version,
                kind: agent.kind,
                latest,
            }
        });
        Ok(AgentStandings { checked_at_unix_ms, agents: agents.collect() })
    }
}

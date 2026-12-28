//! [`RunAgentUpdatesHandler`].

use domain::{AgentUpdateFailure, AgentUpdateState, VersionStanding};

use crate::agent_update::AgentUpdatePorts;
use crate::agent_update::installed_agent::InstalledAgent;
use crate::agent_update::ports::ReleaseQuestion;
use crate::shared::ports::PortError;

/// Runs the updates that wait, one at a time: two of them may use the same installer.
pub struct RunAgentUpdatesHandler<'a> {
    ports: AgentUpdatePorts<'a>,
}

impl<'a> RunAgentUpdatesHandler<'a> {
    /// Creates the handler.
    #[must_use]
    pub const fn new(ports: AgentUpdatePorts<'a>) -> Self {
        Self { ports }
    }

    /// Goes once through the line. The ones of a CLI at work stay in it.
    pub async fn handle(&self) -> Result<(), PortError> {
        for (kind, _) in self.ports.desk.all() {
            // The person may have given up while the one before ran.
            let Some(mut update) = self.ports.desk.get(&kind) else { continue };
            if *update.state() != AgentUpdateState::Waiting
                || self.ports.at_work().await?.contains(&kind)
            {
                continue;
            }
            update.begin();
            self.ports.desk.put(&kind, update);
            if let Err(failure) = self.update(&kind).await {
                if let Some(mut failed) = self.ports.desk.get(&kind) {
                    failed.fail(failure);
                    self.ports.desk.put(&kind, failed);
                }
            } else {
                self.ports.desk.remove(&kind);
            }
        }
        Ok(())
    }

    async fn update(&self, kind: &str) -> Result<(), AgentUpdateFailure> {
        let ports = &self.ports;
        let gone = || AgentUpdateFailure::NotStarted(kind.to_owned());
        let before = ports.installed.list_installed().await.map_err(|_| gone())?;
        let agent = InstalledAgent::all(&before, ports.registry);
        let agent = agent.into_iter().find(|own| own.kind == kind).ok_or_else(gone)?;
        let command = agent.command().ok_or_else(gone)?;
        let tell = |line| ports.desk.write(kind, line);
        let ended = ports.runner.run(&command, &tell).await;
        // Also after a failure: what is installed may be another thing now.
        let after = ports.installed.rescan_installed().await;
        ended?;
        let Ok(after) = after else { return Ok(()) };
        let after = InstalledAgent::all(&after, ports.registry);
        let version = after.into_iter().find(|own| own.kind == kind).and_then(|own| own.version);
        if version != agent.version {
            return Ok(());
        }
        // It may have been the newest already.
        let questions = agent
            .latest_version()
            .map(|source| ReleaseQuestion { executable: agent.executable.clone(), source });
        let answers = ports.releases.latest(questions.as_slice(), false).await;
        let latest = answers.first().and_then(|own| own.version.as_deref());
        if VersionStanding::of(version.as_deref(), latest) == VersionStanding::Outdated {
            return Err(AgentUpdateFailure::Unchanged);
        }
        Ok(())
    }
}

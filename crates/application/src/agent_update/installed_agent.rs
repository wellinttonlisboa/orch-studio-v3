//! [`InstalledAgent`].

use domain::{
    AgentDistribution, AgentInstaller, AgentUpdateCommand, InstalledAgentsSnapshot,
    LatestVersionSource, version_in,
};

use crate::agent::ports::AgentRegistry;

/// A CLI of this computer, and how it was put here.
pub(super) struct InstalledAgent {
    pub(super) kind: String,
    pub(super) executable: String,
    pub(super) version: Option<String>,
    pub(super) installer: AgentInstaller,
    distribution: AgentDistribution,
}

impl InstalledAgent {
    /// Those that say where they come from.
    pub(super) fn all(
        snapshot: &InstalledAgentsSnapshot,
        registry: &dyn AgentRegistry,
    ) -> Vec<Self> {
        let agents = snapshot.agents().iter().filter(|own| own.installed());
        agents
            .filter_map(|own| {
                let mut providers = registry.providers().iter();
                let provider = providers.find(|one| one.kind().slug() == own.kind().slug())?;
                let distribution = provider.distribution()?;
                let executable = own.executable_path()?.to_owned();
                Some(Self {
                    kind: own.kind().slug().as_str().to_owned(),
                    version: own.version_label().and_then(version_in).map(str::to_owned),
                    installer: AgentInstaller::of(&executable, &distribution),
                    executable,
                    distribution,
                })
            })
            .collect()
    }

    pub(super) fn command(&self) -> Option<AgentUpdateCommand> {
        self.installer.update_command(&self.executable, &self.distribution)
    }

    pub(super) fn latest_version(&self) -> Option<LatestVersionSource> {
        self.installer.latest_version(&self.distribution)
    }

    pub(super) const fn by_hand(&self) -> Option<&'static str> {
        self.distribution.by_hand
    }
}

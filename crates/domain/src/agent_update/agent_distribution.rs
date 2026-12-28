//! [`AgentDistribution`].

use super::LatestVersionSource;

/// How a CLI updates itself.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OwnUpdater {
    /// What its program is asked for.
    pub args: &'static [&'static str],
    /// Parts of the path where only its own installer puts it.
    pub places: &'static [&'static str],
    /// Who knows the newest version of this installation.
    pub latest: LatestVersionSource,
}

/// Where a CLI comes from. Each adapter tells its own.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct AgentDistribution {
    /// Its package in npm.
    pub npm_package: Option<&'static str>,
    /// Its own updater.
    pub updater: Option<OwnUpdater>,
    /// What a person may run when it is not known how it was installed.
    pub by_hand: Option<&'static str>,
}

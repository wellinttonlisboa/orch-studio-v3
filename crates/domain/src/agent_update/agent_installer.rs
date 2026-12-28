//! [`AgentInstaller`].

use super::{AgentDistribution, AgentUpdateCommand, LatestVersionSource};

/// Managers of versions put their copy back, so what is updated inside them does not last.
const NOT_OURS: [&str; 3] = ["/.volta/", "/mise/", "/.asdf/"];

/// What put a CLI in this computer. It is also what has to update it: another one would leave two
/// copies, and the old one in use.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AgentInstaller {
    /// Homebrew.
    Homebrew {
        /// Folder of this Homebrew.
        prefix: String,
        /// Whether it is a cask, and not a formula.
        cask: bool,
        /// Name of the cask or of the formula.
        name: String,
    },
    /// npm.
    Npm {
        /// Folder where its global packages are.
        prefix: String,
        /// Name of the package.
        package: &'static str,
    },
    /// pnpm, by the name of the package.
    Pnpm(&'static str),
    /// Bun, by the name of the package.
    Bun(&'static str),
    /// The installer of the CLI itself.
    Itself,
    /// Nobody that is known here.
    Unknown,
}

impl AgentInstaller {
    /// Reads it from the real path of the program.
    #[must_use]
    pub fn of(executable: &str, distribution: &AgentDistribution) -> Self {
        let path = executable.replace('\\', "/");
        if let Some(homebrew) = homebrew(&path) {
            return homebrew;
        }
        if NOT_OURS.iter().any(|own| path.contains(own)) {
            return Self::Unknown;
        }
        let own = distribution.updater.as_ref();
        if own.is_some_and(|own| own.places.iter().any(|place| path.contains(place))) {
            return Self::Itself;
        }
        let Some(package) = distribution.npm_package else {
            return Self::Unknown;
        };
        if path.contains("/pnpm/") {
            return Self::Pnpm(package);
        }
        if path.contains("/.bun/") {
            return Self::Bun(package);
        }
        // In Windows npm leaves a script beside its packages, and not a link into them.
        let packages = path.split_once(&format!("/node_modules/{package}/"));
        let folder =
            packages.map(|(before, _)| before.strip_suffix("/lib").unwrap_or(before)).or_else(
                || path.rsplit_once('/').map(|(own, _)| own).filter(|own| own.ends_with("/npm")),
            );
        folder.map_or(Self::Unknown, |own| Self::Npm { prefix: own.to_owned(), package })
    }

    /// Stable name.
    #[must_use]
    pub const fn as_str(&self) -> &'static str {
        match self {
            Self::Homebrew { .. } => "homebrew",
            Self::Npm { .. } => "npm",
            Self::Pnpm(_) => "pnpm",
            Self::Bun(_) => "bun",
            Self::Itself => "itself",
            Self::Unknown => "unknown",
        }
    }

    /// What updates this installation. None when it is not known.
    #[must_use]
    pub fn update_command(
        &self,
        executable: &str,
        distribution: &AgentDistribution,
    ) -> Option<AgentUpdateCommand> {
        let newest = |package: &str| format!("{package}@latest");
        Some(match self {
            Self::Homebrew { prefix, cask, name } => {
                let kind = if *cask { "--cask" } else { "--formula" };
                AgentUpdateCommand::new(format!("{prefix}/bin/brew"), &["upgrade", kind, name])
            }
            Self::Npm { prefix, package } => {
                let args = ["install", "--global", "--prefix", prefix, &newest(package)];
                AgentUpdateCommand::new("npm", &args)
            }
            Self::Pnpm(package) => {
                AgentUpdateCommand::new("pnpm", &["add", "--global", &newest(package)])
            }
            Self::Bun(package) => {
                AgentUpdateCommand::new("bun", &["add", "--global", &newest(package)])
            }
            Self::Itself => {
                AgentUpdateCommand::new(executable, distribution.updater.as_ref()?.args)
            }
            Self::Unknown => return None,
        })
    }

    /// Who knows the newest version that this installation can get.
    #[must_use]
    pub fn latest_version(&self, distribution: &AgentDistribution) -> Option<LatestVersionSource> {
        match self {
            Self::Homebrew { cask, name, .. } => {
                Some(LatestVersionSource::Homebrew { cask: *cask, name: name.clone() })
            }
            Self::Npm { package, .. } | Self::Pnpm(package) | Self::Bun(package) => {
                Some(LatestVersionSource::Npm(package))
            }
            Self::Itself | Self::Unknown => {
                let own = distribution.updater.as_ref().map(|own| own.latest.clone());
                own.or_else(|| distribution.npm_package.map(LatestVersionSource::Npm))
            }
        }
    }
}

fn homebrew(path: &str) -> Option<AgentInstaller> {
    let (prefix, cask, rest) = [("/Caskroom/", true), ("/Cellar/", false)]
        .into_iter()
        .find_map(|(place, cask)| path.split_once(place).map(|(own, rest)| (own, cask, rest)))?;
    let name = rest.split('/').next()?;
    // What is inside of its Node.js was put there by npm.
    let is_node = name == "node" || name.starts_with("node@");
    (!is_node).then(|| AgentInstaller::Homebrew {
        prefix: prefix.to_owned(),
        cask,
        name: name.to_owned(),
    })
}

#[cfg(test)]
mod tests {
    use super::super::{AgentDistribution, LatestVersionSource, OwnUpdater};
    use super::AgentInstaller;

    const PACKAGE: &str = "@openai/codex";

    fn codex() -> AgentDistribution {
        AgentDistribution {
            npm_package: Some(PACKAGE),
            updater: Some(OwnUpdater {
                args: &["update"],
                places: &["/packages/standalone/"],
                latest: LatestVersionSource::Page("https://own"),
            }),
            by_hand: None,
        }
    }

    #[test]
    fn each_installation_is_updated_by_who_made_it() {
        for (path, installer, command) in [
            ("/opt/homebrew/Caskroom/codex/0.166.0/codex", "homebrew", "brew upgrade --cask codex"),
            (
                "/home/linuxbrew/.linuxbrew/Cellar/codex/1/libexec/lib/node_modules/@openai/codex/x",
                "homebrew",
                "brew upgrade --formula codex",
            ),
            (
                "/opt/homebrew/lib/node_modules/@openai/codex/bin/codex.js",
                "npm",
                "npm install --global --prefix /opt/homebrew @openai/codex@latest",
            ),
            (
                "/opt/homebrew/Cellar/node/26.1/lib/node_modules/@openai/codex/bin/codex.js",
                "npm",
                "npm install --global --prefix /opt/homebrew/Cellar/node/26.1 @openai/codex@latest",
            ),
            (
                r"C:\Users\Ana Lima\AppData\Roaming\npm\codex.cmd",
                "npm",
                "npm install --global --prefix \"C:/Users/Ana Lima/AppData/Roaming/npm\" \
                 @openai/codex@latest",
            ),
            ("/Users/ana/Library/pnpm/codex", "pnpm", "pnpm add --global @openai/codex@latest"),
            (
                "/Users/ana/.bun/install/global/node_modules/@openai/codex/bin/codex.js",
                "bun",
                "bun add --global @openai/codex@latest",
            ),
            ("/Users/ana/.codex/packages/standalone/1/codex", "itself", "codex update"),
        ] {
            let own = AgentInstaller::of(path, &codex());
            assert_eq!(own.as_str(), installer, "{path}");
            let told = own.update_command(path, &codex()).expect("command").to_string();
            assert_eq!(told, command);
        }
    }

    #[test]
    fn an_installation_of_nobody_known_is_left_alone() {
        for path in ["/usr/bin/codex", "/Users/ana/.volta/tools/node_modules/@openai/codex/x"] {
            let own = AgentInstaller::of(path, &codex());
            assert_eq!(own, AgentInstaller::Unknown);
            assert!(own.update_command(path, &codex()).is_none());
            assert_eq!(
                own.latest_version(&codex()),
                Some(LatestVersionSource::Page("https://own"))
            );
        }
        assert!(AgentInstaller::Unknown.latest_version(&AgentDistribution::default()).is_none());
    }
}

//! Versions as the CLIs tell them.

use std::cmp::Ordering;

/// How the version of this computer stands.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VersionStanding {
    /// There is nothing newer.
    UpToDate,
    /// There is a newer one.
    Outdated,
    /// One of the two could not be known.
    Unknown,
}

impl VersionStanding {
    /// Compares what is installed with the newest.
    #[must_use]
    pub fn of(installed: Option<&str>, latest: Option<&str>) -> Self {
        let (Some(installed), Some(latest)) = (installed, latest) else {
            return Self::Unknown;
        };
        match numbers(installed).cmp(&numbers(latest)) {
            Ordering::Less => Self::Outdated,
            // The same numbers with another ending: a preview, or another build of the day.
            Ordering::Equal if installed != latest => Self::Outdated,
            Ordering::Equal | Ordering::Greater => Self::UpToDate,
        }
    }

    /// Stable name.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::UpToDate => "up_to_date",
            Self::Outdated => "outdated",
            Self::Unknown => "unknown",
        }
    }
}

/// The version inside of a line such as `codex-cli 0.166.0`.
#[must_use]
pub fn version_in(line: &str) -> Option<&str> {
    line.split([' ', '\t', ',', '(', ')'])
        .map(|own| own.strip_prefix('v').unwrap_or(own))
        .find(|own| own.starts_with(|one: char| one.is_ascii_digit()) && own.contains('.'))
}

fn numbers(version: &str) -> Vec<u64> {
    let end = version.find(|one: char| one != '.' && !one.is_ascii_digit());
    let own = &version[..end.unwrap_or(version.len())];
    let mut parts: Vec<u64> = own.split('.').map(|part| part.parse().unwrap_or(0)).collect();
    // `1.2` is the same as `1.2.0`.
    while parts.last() == Some(&0) {
        parts.pop();
    }
    parts
}

#[cfg(test)]
mod tests {
    use super::{VersionStanding, version_in};

    #[test]
    fn the_version_is_found_among_the_words() {
        for (line, version) in [
            ("2.1.352 (Claude Code)", Some("2.1.352")),
            ("codex-cli 0.166.0", Some("0.166.0")),
            ("v1.19.6", Some("1.19.6")),
            ("2026.12.23-045d656", Some("2026.12.23-045d656")),
            ("2.1.360,abc", Some("2.1.360")),
            ("kiro", None),
        ] {
            assert_eq!(version_in(line), version);
        }
    }

    #[test]
    fn versions_are_compared_by_their_numbers() {
        use VersionStanding::{Outdated, Unknown, UpToDate};
        for (installed, latest, standing) in [
            (Some("2.1.9"), Some("2.1.10"), Outdated),
            (Some("2.1.10"), Some("2.1.10"), UpToDate),
            (Some("2.2.0"), Some("2.1.10"), UpToDate),
            (Some("0.53.0-nightly.1"), Some("0.53.0"), Outdated),
            (Some("2026.12.23-045d656"), Some("2026.12.27-1a2b3c4"), Outdated),
            (Some("1.0"), None, Unknown),
            (None, Some("1.0"), Unknown),
        ] {
            assert_eq!(VersionStanding::of(installed, latest), standing, "{installed:?}");
        }
    }
}

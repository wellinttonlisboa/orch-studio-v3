//! [`InstalledAgentsSnapshot`] cache value.

use super::detected_agent::DetectedAgent;

/// Latest agent detection snapshot.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InstalledAgentsSnapshot {
    detected_at: String,
    agents: Vec<DetectedAgent>,
}

impl InstalledAgentsSnapshot {
    /// Builds a snapshot.
    #[must_use]
    pub fn new(detected_at: String, agents: Vec<DetectedAgent>) -> Self {
        Self { detected_at, agents }
    }

    /// RFC3339 detection instant.
    #[must_use]
    pub fn detected_at(&self) -> &str {
        &self.detected_at
    }

    /// Detected agents ordered by kind ordinal.
    #[must_use]
    pub fn agents(&self) -> &[DetectedAgent] {
        &self.agents
    }

    /// Whether installation-relevant state differs (ignores `detected_at` / `probed_at`).
    #[must_use]
    pub fn materially_differs_from(&self, other: &Self) -> bool {
        if self.agents.len() != other.agents.len() {
            return true;
        }
        self.agents
            .iter()
            .zip(other.agents.iter())
            .any(|(left, right)| !left.materially_same_as(right))
    }
}

#[cfg(test)]
mod tests {
    use super::InstalledAgentsSnapshot;
    use crate::{
        AgentCapabilities, AgentCapabilityProfile, AgentKind, AgentKindSlug, CapabilitySource,
        DetectedAgent,
    };

    fn sample_agent(path: Option<&str>, version: Option<&str>) -> DetectedAgent {
        let kind = AgentKind::new(AgentKindSlug::new("cursor_cli").expect("slug"), "Cursor", 1)
            .expect("kind");
        DetectedAgent::new(
            kind,
            true,
            path.map(str::to_owned),
            version.map(str::to_owned),
            AgentCapabilityProfile::new(
                AgentCapabilities::MCP,
                CapabilitySource::Probed,
                Some("2020-01-01T00:00:00Z".to_owned()),
            ),
        )
    }

    #[test]
    fn ignores_timestamp_only_differences() {
        let first = InstalledAgentsSnapshot::new(
            "2020-01-01T00:00:00Z".to_owned(),
            vec![sample_agent(Some("/bin/a"), Some("1"))],
        );
        let profile = AgentCapabilityProfile::new(
            AgentCapabilities::MCP,
            CapabilitySource::Probed,
            Some("2021-01-01T00:00:00Z".to_owned()),
        );
        let second_agent = DetectedAgent::new(
            sample_agent(Some("/bin/a"), Some("1")).kind().clone(),
            true,
            Some("/bin/a".to_owned()),
            Some("1".to_owned()),
            profile,
        );
        let second =
            InstalledAgentsSnapshot::new("2021-06-01T12:00:00Z".to_owned(), vec![second_agent]);
        assert!(!first.materially_differs_from(&second));
    }

    #[test]
    fn detects_executable_path_changes() {
        let first = InstalledAgentsSnapshot::new(
            "2020-01-01T00:00:00Z".to_owned(),
            vec![sample_agent(Some("/bin/a"), Some("1"))],
        );
        let second = InstalledAgentsSnapshot::new(
            "2020-01-01T00:00:00Z".to_owned(),
            vec![sample_agent(Some("/bin/b"), Some("1"))],
        );
        assert!(first.materially_differs_from(&second));
    }
}

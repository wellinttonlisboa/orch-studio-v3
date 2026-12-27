//! [`DetectedAgent`] probe result.

use super::agent_capability_profile::AgentCapabilityProfile;
use super::agent_kind::AgentKind;

/// Host probe result for one agent kind.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DetectedAgent {
    kind: AgentKind,
    installed: bool,
    executable_path: Option<String>,
    version_label: Option<String>,
    capability_profile: AgentCapabilityProfile,
}

impl DetectedAgent {
    /// Full probe snapshot.
    #[must_use]
    pub const fn new(
        kind: AgentKind,
        installed: bool,
        executable_path: Option<String>,
        version_label: Option<String>,
        capability_profile: AgentCapabilityProfile,
    ) -> Self {
        Self { kind, installed, executable_path, version_label, capability_profile }
    }

    /// Kind metadata (includes ordering).
    #[must_use]
    pub fn kind(&self) -> &AgentKind {
        &self.kind
    }

    /// Whether the executable exists on PATH.
    #[must_use]
    pub const fn installed(&self) -> bool {
        self.installed
    }

    /// Resolved binary path when installed.
    #[must_use]
    pub fn executable_path(&self) -> Option<&str> {
        self.executable_path.as_deref()
    }

    /// Parsed version string when probing succeeded.
    #[must_use]
    pub fn version_label(&self) -> Option<&str> {
        self.version_label.as_deref()
    }

    /// Capability profile (probed or fallback).
    #[must_use]
    pub const fn capability_profile(&self) -> &AgentCapabilityProfile {
        &self.capability_profile
    }

    /// Whether installation-relevant fields match another probe (ignores probe timestamps).
    #[must_use]
    pub fn materially_same_as(&self, other: &Self) -> bool {
        self.kind == other.kind
            && self.installed == other.installed
            && self.executable_path == other.executable_path
            && self.version_label == other.version_label
            && self.capability_profile.capabilities() == other.capability_profile.capabilities()
            && self.capability_profile.source() == other.capability_profile.source()
    }
}

//! Hexagonal ports — inward-facing traits implemented by infrastructure adapters.

use async_trait::async_trait;
use orch_domain::{AgentCapabilities, AgentKind};

use crate::dto::{DetectedAgentDto, ProjectDto};

/// Persistence port for known projects.
#[async_trait]
pub trait ProjectRepository: Send + Sync {
    /// Lists every registered project.
    async fn list_projects(&self) -> Result<Vec<ProjectDto>, PortError>;
}

/// Detects and describes a single agent CLI kind.
#[async_trait]
pub trait AgentProvider: Send + Sync {
    /// Kind handled by this adapter.
    fn kind(&self) -> AgentKind;

    /// Declared capabilities when installed.
    fn declared_capabilities(&self) -> AgentCapabilities;

    /// Probes the host OS for an installation.
    async fn detect(&self) -> Result<DetectedAgentDto, PortError>;
}

/// Registry of all [`AgentProvider`] adapters.
pub trait AgentRegistry: Send + Sync {
    /// Every registered provider.
    fn providers(&self) -> &[Box<dyn AgentProvider>];
}

/// Optional CLI strength — hooks (kept out of core detection flow).
pub trait SupportsHooks {
    /// Whether hook scripts are supported.
    fn supports_hooks(&self) -> bool;
}

/// Optional CLI strength — token streaming.
pub trait SupportsTokenStream {
    /// Whether streaming output is supported.
    fn supports_token_stream(&self) -> bool;
}

/// Optional CLI strength — terminal integration.
pub trait SupportsTerminalMod {
    /// Whether terminal attach/spawn is supported.
    fn supports_terminal(&self) -> bool;
}

/// Optional CLI strength — rule / instruction sync.
pub trait SupportsRuleSync {
    /// Whether workspace rules can sync to the agent.
    fn supports_rule_sync(&self) -> bool;
}

/// Port-level failures (infrastructure / environment).
#[derive(Debug, thiserror::Error)]
pub enum PortError {
    /// Underlying I/O failure.
    #[error("io error: {0}")]
    Io(String),

    /// Repository or config could not be read.
    #[error("repository error: {0}")]
    Repository(String),

    /// Agent probe failed unexpectedly.
    #[error("agent detection error: {0}")]
    AgentDetection(String),
}

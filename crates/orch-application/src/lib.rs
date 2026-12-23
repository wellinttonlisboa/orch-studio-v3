#![forbid(unsafe_code)]
#![deny(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
#![cfg_attr(test, allow(clippy::unwrap_used, clippy::expect_used))]

//! # Orch Application
//!
//! Use cases and port traits. Depends **only** on [`orch_domain`].

pub mod dto;
pub mod ports;
pub mod use_cases;

pub use dto::{
    AgentCapabilitiesDto, DetectedAgentDto, HealthStatusDto, ProjectDto, SystemHealthDto,
    TransportKindDto,
};
pub use ports::{
    AgentProvider, AgentRegistry, ProjectRepository, SupportsHooks, SupportsRuleSync,
    SupportsTerminalMod, SupportsTokenStream,
};
pub use use_cases::{APPLICATION_VERSION, DetectInstalledAgents, GetSystemHealth, ListProjects};

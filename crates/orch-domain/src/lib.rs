#![forbid(unsafe_code)]
#![deny(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
#![cfg_attr(test, allow(clippy::unwrap_used, clippy::expect_used))]

//! Pure domain model for Orch Studio v3 (zero I/O).

pub mod agent;
pub mod board;
pub mod doctor;
pub mod git;
pub mod knowledge;
pub mod mcp;
pub mod project;
pub mod rag;
pub mod sprints;
pub mod terminal;

pub use agent::{
    AgentCapabilities, AgentCapabilityProfile, AgentKind, AgentKindSlug, AgentRuleSyncEntry,
    AgentTelemetryEvent, CanonicalProjectRules, CapabilitySource, DetectedAgent,
    InstalledAgentsSnapshot, RuleSyncReport, SyncedRuleAction, SyncedRuleFile, TokenUsage,
};
pub use board::{Board, Card, CardId, CardStatus};
pub use doctor::{
    CheckCategory, CheckId, CheckSeverity, DoctorCheck, DoctorError, DoctorReport, HealthStatus,
};
pub use git::{CommitMessage, GitChangedFile, GitError, GitFileChangeKind, GitStatus};
pub use knowledge::{
    Adr, AdrId, AdrStatus, KnowledgeError, MemoryId, ProjectMemory, ProjectRule, RuleId, RuleScope,
    RuleSeverity,
};
pub use mcp::{
    McpError, McpProbeResult, McpRagExposure, McpServerConfig, McpServerId, McpServerScope,
    McpToolSummary, McpTransport,
};
pub use project::{
    DetectedStack, DisplayName, InitProjectRequest, Project, ProjectAnalysis, ProjectId,
    ProjectInitResult, ProjectPath,
};
pub use rag::{RagChunk, RagConfig, RagError, RagIndexStatus, RagSearchHit, RagSourceKind};
pub use sprints::{
    Sprint, SprintCardLink, SprintError, SprintId, SprintReport, SprintScope, SprintStatus,
};
pub use terminal::{TerminalError, TerminalSession, TerminalSessionId, TerminalSessionState};

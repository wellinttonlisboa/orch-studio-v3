#![forbid(unsafe_code)]
#![deny(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
#![cfg_attr(test, allow(clippy::unwrap_used, clippy::expect_used))]

//! Pure domain model for Orch Studio v3 (zero I/O).

pub mod agent;
pub mod board;
pub mod git;
pub mod project;
pub mod terminal;

pub use agent::{AgentCapabilities, AgentKind, AgentKindSlug, DetectedAgent};
pub use board::{Board, Card, CardId, CardStatus};
pub use git::{CommitMessage, GitChangedFile, GitError, GitFileChangeKind, GitStatus};
pub use project::{DisplayName, Project, ProjectId, ProjectPath};
pub use terminal::{TerminalError, TerminalSession, TerminalSessionId, TerminalSessionState};

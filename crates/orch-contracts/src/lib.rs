//! Serializable v3 API / IPC contracts and domain mappers.

/// Agent detection DTOs.
pub mod agent;
#[allow(missing_docs)]
pub mod board;
/// Doctor DTOs.
pub mod doctor;
pub mod flow;
#[allow(missing_docs)]
pub mod git;
pub mod knowledge;
/// MCP server DTOs.
pub mod mcp;
/// Project DTOs.
pub mod project;
/// Quality metrics DTOs.
pub mod quality;
/// RAG DTOs.
pub mod rag;
/// Settings DTOs.
pub mod settings;
/// Skills DTOs.
pub mod skills;
pub mod sprints;
/// System health DTOs.
pub mod system;
#[allow(missing_docs)]
pub mod terminal;
pub mod worktree;

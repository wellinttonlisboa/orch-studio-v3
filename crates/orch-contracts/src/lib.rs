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
/// RAG DTOs.
pub mod rag;
pub mod sprints;
/// System health DTOs.
pub mod system;
#[allow(missing_docs)]
pub mod terminal;
pub mod worktree;

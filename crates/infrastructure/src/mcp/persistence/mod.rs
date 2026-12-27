//! MCP persistence adapters.

mod file_mcp_knowledge_exposure_repository;
mod file_mcp_server_repository;
mod mcp_stored_schema;
mod sqlite_mcp_check_repository;

pub use file_mcp_knowledge_exposure_repository::FileMcpKnowledgeExposureRepository;
pub use file_mcp_server_repository::FileMcpServerRepository;
pub use sqlite_mcp_check_repository::SqliteMcpCheckRepository;

#[cfg(test)]
mod file_mcp_server_repository_tests;

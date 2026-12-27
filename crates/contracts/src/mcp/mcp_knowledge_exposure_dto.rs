//! MCP knowledge exposure DTO.

use domain::McpKnowledgeExposure;
use serde::{Deserialize, Serialize};
use specta::Type;

/// Per-project MCP tool exposure flags.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct McpKnowledgeExposureDto {
    /// Expose `knowledge_search`.
    pub search: bool,
    /// Expose `knowledge_list`.
    pub list: bool,
}

impl From<McpKnowledgeExposure> for McpKnowledgeExposureDto {
    fn from(value: McpKnowledgeExposure) -> Self {
        Self { search: value.search, list: value.list }
    }
}

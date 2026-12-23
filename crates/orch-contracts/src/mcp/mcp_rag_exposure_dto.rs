//! MCP RAG exposure DTO.

use orch_domain::McpRagExposure;
use serde::{Deserialize, Serialize};
use specta::Type;
use utoipa::ToSchema;

/// Per-project MCP tool exposure flags.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type, ToSchema)]
pub struct McpRagExposureDto {
    /// Expose `rag_search`.
    pub expose_rag_search: bool,
    /// Expose `rag_status`.
    pub expose_rag_status: bool,
    /// Expose `knowledge_list`.
    pub expose_knowledge_list: bool,
}

impl From<McpRagExposure> for McpRagExposureDto {
    fn from(value: McpRagExposure) -> Self {
        Self {
            expose_rag_search: value.expose_rag_search(),
            expose_rag_status: value.expose_rag_status(),
            expose_knowledge_list: value.expose_knowledge_list(),
        }
    }
}

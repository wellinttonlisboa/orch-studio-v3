//! Serde schemas for MCP persistence.

use serde::{Deserialize, Serialize};

/// One persisted MCP server row.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StoredMcpServer {
    pub id: String,
    pub display_name: String,
    pub scope_kind: String,
    pub project_id: Option<String>,
    pub enabled: bool,
    pub transport_kind: String,
    pub command: Option<String>,
    pub args: Vec<String>,
    pub env: Vec<String>,
    pub url: Option<String>,
    pub headers: Vec<String>,
    /// Writing tools a person turned on.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub allowed_writes: Vec<String>,
    /// Reading tools a person turned off.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub refused_reads: Vec<String>,
}

/// Global MCP config file.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct StoredMcpFile {
    pub servers: Vec<StoredMcpServer>,
}

/// Per-project MCP RAG exposure file.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StoredMcpRagExposure {
    pub expose_rag_search: bool,
    pub expose_rag_status: bool,
    pub expose_knowledge_list: bool,
}

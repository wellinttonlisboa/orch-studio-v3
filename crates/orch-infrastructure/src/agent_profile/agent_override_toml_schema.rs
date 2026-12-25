//! Serde schema for `.orch-v3/agents/*.toml` (infrastructure only).

use serde::{Deserialize, Serialize};

/// On-disk override document.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct StoredAgentOverride {
    /// CLI provider slug override.
    pub provider_id: Option<String>,
    /// Model id override.
    pub model_id: Option<String>,
    /// Reasoning effort token.
    pub reasoning_effort: Option<String>,
    /// Permission ceiling token.
    pub permission_ceiling: Option<String>,
    /// Stage binding tokens.
    pub stage_bindings: Option<Vec<String>>,
    /// Skill slugs.
    pub skill_ids: Option<Vec<String>>,
    /// MCP server ids.
    pub allowed_mcp_servers: Option<Vec<String>>,
    /// Extra system instructions.
    pub system_instructions: Option<String>,
}

//! Query output.

use orch_domain::{Project, RagConfig};

/// Registration outcome with enabled RAG config.
pub struct CreateStandaloneRagProjectOutput {
    /// Registered project aggregate.
    pub project: Project,
    /// RAG configuration written for the project.
    pub rag_config: RagConfig,
}

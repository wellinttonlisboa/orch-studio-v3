//! Result of standalone RAG project creation.

use orch_application::rag::use_cases::CreateStandaloneRagProjectOutput;
use serde::{Deserialize, Serialize};
use specta::Type;

use crate::project::ProjectDto;
use crate::rag::RagConfigDto;

/// Registered project with RAG pre-enabled.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct CreateStandaloneRagProjectResultDto {
    /// Newly registered project.
    pub project: ProjectDto,
    /// Persisted RAG configuration.
    pub rag_config: RagConfigDto,
}

impl From<CreateStandaloneRagProjectOutput> for CreateStandaloneRagProjectResultDto {
    fn from(value: CreateStandaloneRagProjectOutput) -> Self {
        Self {
            project: ProjectDto::from(value.project),
            rag_config: RagConfigDto::from(value.rag_config),
        }
    }
}

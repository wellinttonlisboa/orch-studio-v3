//! Combined RAG status response.

use orch_application::rag::use_cases::GetRagStatusOutput;
use serde::{Deserialize, Serialize};
use specta::Type;
use utoipa::ToSchema;

use super::rag_config_dto::RagConfigDto;
use super::rag_index_status_dto::RagIndexStatusDto;

/// Configuration plus index snapshot.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type, ToSchema)]
pub struct RagStatusDto {
    /// Persisted settings.
    pub config: RagConfigDto,
    /// Observed index status.
    pub status: RagIndexStatusDto,
}

impl From<GetRagStatusOutput> for RagStatusDto {
    fn from(value: GetRagStatusOutput) -> Self {
        Self {
            config: RagConfigDto::from(value.config),
            status: RagIndexStatusDto::from(value.status),
        }
    }
}

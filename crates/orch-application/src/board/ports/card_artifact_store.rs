//! Outbound port for card spec artifacts under `.orch-v3/specs/<card>/`.

use async_trait::async_trait;
use orch_domain::{Card, CardArtifactPresence, CardId, ProjectId};

use crate::shared::ports::PortError;

/// Reads and writes validated relative paths inside a card's spec directory.
#[async_trait]
pub trait CardArtifactStore: Send + Sync {
    /// Returns which standard artifacts exist.
    async fn presence(
        &self,
        project_id: &ProjectId,
        card: &Card,
    ) -> Result<CardArtifactPresence, PortError>;

    /// Reads a relative file path (e.g. `spec.md`, `plan.md`, `prompts/task-1.md`).
    async fn read(
        &self,
        project_id: &ProjectId,
        card: &Card,
        relative_path: &str,
    ) -> Result<String, PortError>;

    /// Writes a relative file path, creating parent directories when needed.
    async fn write(
        &self,
        project_id: &ProjectId,
        card: &Card,
        relative_path: &str,
        content: &str,
    ) -> Result<(), PortError>;

    /// Lists relative file paths directly under `prompts/` when present.
    async fn list_prompts(
        &self,
        project_id: &ProjectId,
        card_id: &CardId,
        spec_dir: &str,
    ) -> Result<Vec<String>, PortError>;
}

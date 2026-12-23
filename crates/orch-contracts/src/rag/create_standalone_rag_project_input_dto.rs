//! Input for scaffolding a standalone RAG project.

use serde::{Deserialize, Serialize};
use specta::Type;
use utoipa::ToSchema;

/// Request body to create a RAG-first project folder and register it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type, ToSchema)]
pub struct CreateStandaloneRagProjectInputDto {
    /// Parent directory that will contain the new folder.
    pub parent_path: String,
    /// New directory name under `parent_path`.
    pub folder_name: String,
    /// Optional display label (defaults to `folder_name`).
    pub display_name: Option<String>,
    /// Run `git init` when bootstrapping.
    pub init_git: bool,
}

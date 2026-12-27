//! MCP registry input DTO.

use domain::McpRegistryInput;
use serde::{Deserialize, Serialize};
use specta::Type;

/// A value that a server of the registry asks for.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct McpRegistryInputDto {
    /// Name of the variable, header, or argument.
    pub id: String,
    /// Words of who published the server.
    pub description: String,
    /// Whether it goes to the vault.
    pub secret: bool,
    /// Whether the server cannot work without it.
    pub required: bool,
    /// Value to begin with.
    pub default: Option<String>,
    /// The only values that it takes, when they are known.
    pub choices: Vec<String>,
}

impl From<&McpRegistryInput> for McpRegistryInputDto {
    fn from(value: &McpRegistryInput) -> Self {
        Self {
            id: value.id.clone(),
            description: value.description.clone(),
            secret: value.secret,
            required: value.required,
            default: value.default.clone(),
            choices: value.choices.clone(),
        }
    }
}

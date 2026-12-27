//! MCP registry option DTO.

use domain::{McpRegistryOption, McpTransport};
use serde::{Deserialize, Serialize};
use specta::Type;

use super::mcp_registry_input_dto::McpRegistryInputDto;
use super::mcp_transport_dto::McpTransportDto;

/// One way to run a server of the registry.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct McpRegistryOptionDto {
    /// `npm`, `pypi`, `docker` or `remote`.
    pub source: String,
    /// Connection, with `{{input}}` where a typed value goes.
    pub transport: McpTransportDto,
    /// Values that it asks for.
    pub inputs: Vec<McpRegistryInputDto>,
    /// Whether this computer does not have the program that runs it.
    pub program_missing: bool,
}

impl McpRegistryOptionDto {
    /// `missing` are the programs that this computer does not have.
    pub(super) fn of(value: &McpRegistryOption, missing: &[String]) -> Self {
        let program_missing = matches!(
            &value.transport,
            McpTransport::Stdio { command, .. } if missing.contains(command)
        );
        Self {
            source: value.source.as_str().to_owned(),
            transport: McpTransportDto::from(&value.transport),
            inputs: value.inputs.iter().map(McpRegistryInputDto::from).collect(),
            program_missing,
        }
    }
}

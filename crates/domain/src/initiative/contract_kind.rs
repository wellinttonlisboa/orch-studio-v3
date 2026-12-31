//! [`ContractKind`].

use super::initiative_error::InitiativeError;

/// Kind of a shared contract artifact.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ContractKind {
    /// OpenAPI document.
    OpenApi,
    /// Avro schema.
    Avro,
    /// Shared types.
    Types,
}

impl ContractKind {
    /// Stable token.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::OpenApi => "openapi",
            Self::Avro => "avro",
            Self::Types => "types",
        }
    }

    /// Parses a token.
    pub fn parse(raw: &str) -> Result<Self, InitiativeError> {
        match raw {
            "openapi" | "open_api" => Ok(Self::OpenApi),
            "avro" => Ok(Self::Avro),
            "types" => Ok(Self::Types),
            other => Err(InitiativeError::InvalidContract(other.to_owned())),
        }
    }
}

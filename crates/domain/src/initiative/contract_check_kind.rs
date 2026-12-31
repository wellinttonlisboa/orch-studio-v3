//! [`ContractCheckKind`].

/// Named contract check shown on the approval screen.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ContractCheckKind {
    /// The OpenAPI document is valid.
    OpenApiValid,
    /// The Avro event is backward compatible.
    AvroBackwardCompatible,
    /// The dependency graph has no cycles.
    DagAcyclic,
}

impl ContractCheckKind {
    /// Stable token.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::OpenApiValid => "openapi_valid",
            Self::AvroBackwardCompatible => "avro_backward_compatible",
            Self::DagAcyclic => "dag_acyclic",
        }
    }

    /// Parses a token.
    #[must_use]
    pub fn parse(raw: &str) -> Option<Self> {
        match raw {
            "openapi_valid" => Some(Self::OpenApiValid),
            "avro_backward_compatible" => Some(Self::AvroBackwardCompatible),
            "dag_acyclic" => Some(Self::DagAcyclic),
            _ => None,
        }
    }
}

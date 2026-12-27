//! [`McpCatalogInput`].

/// A value a recommended server asks for when it is added.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct McpCatalogInput {
    /// Stable id.
    pub id: String,
    /// Whether the value goes to the vault.
    pub secret: bool,
    /// Whether the server cannot work without it.
    pub required: bool,
}

impl McpCatalogInput {
    /// Text the value replaces.
    #[must_use]
    pub fn placeholder(&self) -> String {
        format!("{{{{{}}}}}", self.id)
    }
}

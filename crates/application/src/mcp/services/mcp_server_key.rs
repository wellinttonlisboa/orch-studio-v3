//! [`McpServerKey`].

/// A credential a server reads from the vault.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct McpServerKey {
    /// Environment variable or header.
    pub entry: String,
    /// Whether the vault has its value.
    pub kept: bool,
}

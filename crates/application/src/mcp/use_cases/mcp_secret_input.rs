//! [`McpSecretInput`].

/// A credential a person typed for a server.
#[derive(Clone)]
pub struct McpSecretInput {
    /// Environment variable or header that reads it.
    pub entry: String,
    /// The value; it goes to the vault and nowhere else.
    pub value: String,
}

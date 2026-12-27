//! [`McpRegistryInput`].

/// A value that a server of the registry asks for.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct McpRegistryInput {
    /// Name of the variable, header, or argument.
    pub id: String,
    /// What it is, in the words of who published the server.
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

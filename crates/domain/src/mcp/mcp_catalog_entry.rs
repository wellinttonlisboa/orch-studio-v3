//! [`McpCatalogEntry`].

use super::mcp_catalog_input::McpCatalogInput;
use super::mcp_catalog_sign_in::McpCatalogSignIn;
use super::mcp_transport::McpTransport;

/// A server Code Studio recommends. Its words live in the UI catalogs, by id.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct McpCatalogEntry {
    /// Stable id, also the id of the added server.
    pub id: String,
    /// Name of the service.
    pub name: String,
    /// Who maintains the server.
    pub publisher: String,
    /// Whether the service itself maintains it.
    pub official: bool,
    /// Category token.
    pub category: String,
    /// Logo id of the icon set, when it has one.
    pub icon: Option<String>,
    /// Connection; credentials hold `{{input}}` where a typed value goes.
    pub transport: McpTransport,
    /// Values the server asks for.
    pub inputs: Vec<McpCatalogInput>,
    /// How it signs people in.
    pub sign_in: McpCatalogSignIn,
}

impl McpCatalogEntry {
    /// Variable or header that takes an input.
    #[must_use]
    pub fn credential_for(&self, input: &McpCatalogInput) -> Option<&str> {
        let slot = input.placeholder();
        self.transport.credentials().find(|(_, value)| value.contains(&slot)).map(|(name, _)| name)
    }

    /// Connection with every input in place. An entry whose input was left empty is dropped, as
    /// servers read an empty variable as a wrong key.
    #[must_use]
    pub fn filled(&self, value: impl Fn(&McpCatalogInput) -> Option<String>) -> McpTransport {
        let mut transport = self.transport.clone();
        for input in &self.inputs {
            let slot = input.placeholder();
            match value(input) {
                Some(text) => {
                    for line in transport.credentials_mut() {
                        *line = line.replace(&slot, &text);
                    }
                }
                None => transport.credentials_mut().retain(|line| !line.contains(&slot)),
            }
        }
        transport
    }
}

#[cfg(test)]
mod tests {
    use super::McpCatalogEntry;
    use crate::{McpCatalogInput, McpCatalogSignIn, McpTransport};

    #[test]
    fn inputs_take_their_place_and_empty_ones_take_their_line_away() {
        let input = |id: &str| McpCatalogInput { id: id.into(), secret: true, required: false };
        let entry = McpCatalogEntry {
            id: "x".into(),
            name: "X".into(),
            publisher: "X".into(),
            official: true,
            category: "code".into(),
            icon: None,
            transport: McpTransport::Http {
                url: "https://x.example".into(),
                headers: vec!["Authorization: Bearer {{token}}".into(), "X-Team: {{team}}".into()],
            },
            inputs: vec![input("token"), input("team")],
            sign_in: McpCatalogSignIn::None,
        };
        assert_eq!(entry.credential_for(&entry.inputs[0]), Some("Authorization"));
        let filled = entry.filled(|input| (input.id == "token").then(|| "vault:global/T".into()));
        assert_eq!(
            filled.credentials().collect::<Vec<_>>(),
            [("Authorization", "Bearer vault:global/T")]
        );
    }
}

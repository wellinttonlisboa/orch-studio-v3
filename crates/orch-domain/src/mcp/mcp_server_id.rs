//! [`McpServerId`] value object.

use super::error::McpError;

/// Stable identifier for a configured MCP server entry.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct McpServerId(String);

impl McpServerId {
    /// Validates and constructs an id (slug: `a-z`, `0-9`, `-`, `_`).
    pub fn new(raw: impl Into<String>) -> Result<Self, McpError> {
        let value = raw.into();
        validate_slug(&value)?;
        Ok(Self(value))
    }

    /// Borrow the canonical slug string.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

fn validate_slug(value: &str) -> Result<(), McpError> {
    if value.is_empty() {
        return Err(McpError::InvalidServerId(value.to_owned()));
    }
    let valid = value.chars().all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_');
    if !valid {
        return Err(McpError::InvalidServerId(value.to_owned()));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::McpServerId;

    #[test]
    fn accepts_slug() {
        let id = McpServerId::new("docs-mcp").expect("valid");
        assert_eq!(id.as_str(), "docs-mcp");
    }
}

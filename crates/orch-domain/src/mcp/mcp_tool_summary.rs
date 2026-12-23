//! [`McpToolSummary`] from `tools/list`.

/// Minimal tool metadata returned by a probe or live session.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct McpToolSummary {
    name: String,
    description: Option<String>,
}

impl McpToolSummary {
    /// Constructs a summary row.
    #[must_use]
    pub fn new(name: impl Into<String>, description: Option<String>) -> Self {
        Self { name: name.into(), description }
    }

    /// Tool name as reported by the server.
    #[must_use]
    pub fn name(&self) -> &str {
        &self.name
    }

    /// Optional description text.
    #[must_use]
    pub fn description(&self) -> Option<&str> {
        self.description.as_deref()
    }
}

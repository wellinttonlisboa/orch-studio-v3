//! [`McpRegistryServer`].

use super::mcp_catalog_entry::McpCatalogEntry;
use super::mcp_publisher::McpPublisher;
use super::mcp_registry_option::McpRegistryOption;
use super::mcp_transport::McpTransport;

/// A server that somebody published in the public MCP registry. The registry only checks the
/// account or the domain of who published it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct McpRegistryServer {
    /// Unique name, such as `io.github.owner/server`.
    pub name: String,
    /// Name for people, or the end of `name`.
    pub title: String,
    /// What it does, in the words and the language of who published it.
    pub description: String,
    /// Version that the ways to run it start.
    pub version: String,
    /// Who published it.
    pub publisher: McpPublisher,
    /// Page of the code.
    pub repository: Option<String>,
    /// When this version was published, as the registry writes it.
    pub published_at: Option<String>,
    /// Ways to run it, the simplest first. Empty when Code Studio knows none of them.
    pub options: Vec<McpRegistryOption>,
}

impl McpRegistryServer {
    /// The recommended server that is this same one, if any.
    #[must_use]
    pub fn recommended<'a>(&self, catalog: &'a [McpCatalogEntry]) -> Option<&'a McpCatalogEntry> {
        catalog.iter().find(|entry| {
            let own = origin(&entry.transport);
            own.is_some() && self.options.iter().any(|option| origin(&option.transport) == own)
        })
    }
}

/// The package or the address behind a connection, whatever its version.
fn origin(transport: &McpTransport) -> Option<&str> {
    match transport {
        McpTransport::Http { url, .. } => Some(url.trim_end_matches('/')),
        McpTransport::Stdio { command, args, .. } if command == "npx" || command == "uvx" => {
            let package = args.iter().find(|arg| !arg.starts_with('-'))?;
            let name = package.split("==").next()?;
            // The first `@` belongs to the name of who publishes it.
            let version = name.get(1..).and_then(|rest| rest.find('@'));
            Some(version.map_or(name, |at| &name[..=at]))
        }
        McpTransport::Stdio { .. } => None,
    }
}

#[cfg(test)]
mod tests {
    use super::{McpTransport, origin};

    #[test]
    fn a_package_is_the_same_whatever_its_version() {
        let run = |command: &str, package: &str| McpTransport::Stdio {
            command: command.to_owned(),
            args: vec!["-y".to_owned(), package.to_owned()],
            env: Vec::new(),
        };
        assert_eq!(origin(&run("npx", "@playwright/mcp@latest")), Some("@playwright/mcp"));
        assert_eq!(origin(&run("npx", "@playwright/mcp")), Some("@playwright/mcp"));
        assert_eq!(origin(&run("npx", "tool@1.0")), Some("tool"));
        assert_eq!(origin(&run("uvx", "tool==1.0")), Some("tool"));
        assert_eq!(origin(&run("docker", "tool")), None);
    }
}

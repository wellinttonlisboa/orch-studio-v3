//! Search in the public MCP registry.

use std::collections::BTreeMap;

use domain::{McpRegistryOption, McpRegistryServer, McpTransport};

use crate::mcp::ports::{McpCatalog, McpRegistry};
use crate::shared::ports::PortError;
use crate::system::ports::LocalPrograms;

/// Shorter texts find almost everything.
const SHORTEST: usize = 2;
const LONGEST: usize = 100;

/// Looks for servers by name.
pub struct SearchMcpRegistryQuery {
    /// Part of the name.
    pub text: String,
    /// Where an earlier page ended.
    pub from: Option<String>,
}

/// A server that was found, with what this computer knows about it.
#[derive(Debug, Clone)]
pub struct FoundMcpServer {
    /// What the registry tells.
    pub server: McpRegistryServer,
    /// Id of the recommended server that is this same one.
    pub recommended: Option<String>,
    /// Programs that its options need and this computer does not have.
    pub missing_programs: Vec<String>,
}

/// Servers that were found.
pub struct SearchMcpRegistryOutput {
    /// Recommended ones first.
    pub servers: Vec<FoundMcpServer>,
    /// Where the next page begins.
    pub next: Option<String>,
}

/// Finds servers that anybody published.
pub struct SearchMcpRegistryHandler<'a> {
    registry: &'a dyn McpRegistry,
    catalog: &'a dyn McpCatalog,
    programs: &'a dyn LocalPrograms,
}

impl<'a> SearchMcpRegistryHandler<'a> {
    /// Creates the handler.
    pub const fn new(
        registry: &'a dyn McpRegistry,
        catalog: &'a dyn McpCatalog,
        programs: &'a dyn LocalPrograms,
    ) -> Self {
        Self { registry, catalog, programs }
    }

    /// Runs the use case.
    pub async fn handle(
        &self,
        query: SearchMcpRegistryQuery,
    ) -> Result<SearchMcpRegistryOutput, PortError> {
        let text = query.text.trim();
        if !(SHORTEST..=LONGEST).contains(&text.chars().count()) {
            return Err(PortError::invalid("mcp.registry_text", ""));
        }
        let page = self.registry.search(text, query.from.as_deref()).await?;
        let mut here: BTreeMap<String, bool> = BTreeMap::new();
        let mut servers = Vec::new();
        for server in page.servers {
            let mut missing_programs = Vec::new();
            for program in server.options.iter().filter_map(program) {
                let known = here.get(program).copied();
                let has = match known {
                    Some(has) => has,
                    None => self.programs.has(program).await,
                };
                here.insert(program.to_owned(), has);
                if !has && !missing_programs.iter().any(|own| own == program) {
                    missing_programs.push(program.to_owned());
                }
            }
            let recommended = server.recommended(self.catalog.entries());
            let recommended = recommended.map(|entry| entry.id.clone());
            servers.push(FoundMcpServer { server, recommended, missing_programs });
        }
        servers.sort_by_key(|own| own.recommended.is_none());
        Ok(SearchMcpRegistryOutput { servers, next: page.next })
    }
}

fn program(option: &McpRegistryOption) -> Option<&str> {
    match &option.transport {
        McpTransport::Stdio { command, .. } => Some(command),
        McpTransport::Http { .. } => None,
    }
}

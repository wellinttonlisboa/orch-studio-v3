//! Add a recommended MCP server.

use crate::mcp::ports::McpCatalog;
use crate::mcp::services::{McpCredentialVault, McpServerLocator};
use crate::mcp::use_cases::McpScopeInput;
use crate::shared::ports::PortError;
use orch_domain::{McpCatalogInput, McpServerConfig};
use std::collections::BTreeMap;

/// Adds a recommended server.
pub struct AddCatalogMcpServerQuery {
    /// Scope selector.
    pub scope: McpScopeInput,
    /// Id in the catalog.
    pub entry_id: String,
    /// Typed values, by input id.
    pub values: BTreeMap<String, String>,
}

/// Adds a recommended server with the values the person typed.
pub struct AddCatalogMcpServerHandler<'a> {
    catalog: &'a dyn McpCatalog,
    locator: McpServerLocator<'a>,
    vault: McpCredentialVault<'a>,
}

impl<'a> AddCatalogMcpServerHandler<'a> {
    /// Creates the handler.
    pub const fn new(
        catalog: &'a dyn McpCatalog,
        locator: McpServerLocator<'a>,
        vault: McpCredentialVault<'a>,
    ) -> Self {
        Self { catalog, locator, vault }
    }

    /// Secrets go to the vault; the stored definition only points at them.
    pub async fn handle(
        &self,
        query: AddCatalogMcpServerQuery,
    ) -> Result<McpServerConfig, PortError> {
        let entry = self
            .catalog
            .entries()
            .iter()
            .find(|entry| entry.id == query.entry_id)
            .ok_or_else(|| PortError::missing("mcp.not_found", query.entry_id))?;
        let scope = self.locator.scope(&query.scope).await?;
        let id = McpServerLocator::id(&entry.id)?;
        if self.locator.servers().get(&scope, &id).await?.is_some() {
            return Err(PortError::Refused { code: "mcp.id_taken", subject: entry.id.clone() });
        }
        let typed = |input: &McpCatalogInput| {
            query.values.get(&input.id).map(|value| value.trim()).filter(|value| !value.is_empty())
        };
        let mut secrets = Vec::new();
        for input in &entry.inputs {
            match (typed(input), entry.credential_for(input)) {
                (None, _) if input.required => {
                    return Err(PortError::Refused {
                        code: "mcp.value_required",
                        subject: input.id.clone(),
                    });
                }
                (Some(value), Some(name)) if input.secret => {
                    let place = McpCredentialVault::place(&id, &scope, name)?;
                    secrets.push((input.id.clone(), name, value, place));
                }
                _ => {}
            }
        }
        let transport = entry.filled(|input| {
            secrets
                .iter()
                .find(|(id, ..)| *id == input.id)
                .map(|(.., place)| place.canonical())
                .or_else(|| typed(input).map(str::to_owned))
        });
        let server = McpServerConfig::new(id.clone(), &entry.name, scope.clone(), transport, true)
            .map_err(PortError::rejected)?;
        for (_, name, value, _) in &secrets {
            self.vault.keep(&id, &scope, name, value).await?;
        }
        self.locator.servers().save(&server).await?;
        Ok(server)
    }
}

#[cfg(test)]
#[path = "add_catalog_mcp_server_test.rs"]
mod handler_test;

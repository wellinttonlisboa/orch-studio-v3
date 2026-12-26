//! [`BuiltinMcpCatalog`].

use orch_application::mcp::ports::McpCatalog;
use orch_domain::{McpCatalogEntry, McpCatalogInput, McpCatalogSignIn, McpTransport};
use serde::Deserialize;

/// One file per server, so that adding one touches nothing else but this list and the words of
/// the UI catalogs.
const FILES: &[&str] = &[
    include_str!("entries/airtable.toml"),
    include_str!("entries/asana.toml"),
    include_str!("entries/atlassian.toml"),
    include_str!("entries/brave-search.toml"),
    include_str!("entries/chrome-devtools.toml"),
    include_str!("entries/cloudflare-docs.toml"),
    include_str!("entries/context7.toml"),
    include_str!("entries/exa.toml"),
    include_str!("entries/figma.toml"),
    include_str!("entries/firecrawl.toml"),
    include_str!("entries/git.toml"),
    include_str!("entries/github.toml"),
    include_str!("entries/gitlab.toml"),
    include_str!("entries/huggingface.toml"),
    include_str!("entries/linear.toml"),
    include_str!("entries/monday.toml"),
    include_str!("entries/mongodb.toml"),
    include_str!("entries/neon.toml"),
    include_str!("entries/notion.toml"),
    include_str!("entries/playwright.toml"),
    include_str!("entries/postgres.toml"),
    include_str!("entries/posthog.toml"),
    include_str!("entries/sentry.toml"),
    include_str!("entries/stripe.toml"),
    include_str!("entries/supabase.toml"),
    include_str!("entries/vercel.toml"),
];

/// Servers shipped with Orch.
pub struct BuiltinMcpCatalog {
    entries: Vec<McpCatalogEntry>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct File {
    id: String,
    name: String,
    publisher: String,
    official: bool,
    category: String,
    icon: Option<String>,
    sign_in: Option<SignIn>,
    setup_url: Option<String>,
    command: Option<String>,
    #[serde(default)]
    args: Vec<String>,
    #[serde(default)]
    env: Vec<String>,
    url: Option<String>,
    #[serde(default)]
    headers: Vec<String>,
    #[serde(default)]
    inputs: Vec<Input>,
}

#[derive(Deserialize)]
#[serde(rename_all = "snake_case")]
enum SignIn {
    Browser,
    RegisteredApp,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Input {
    id: String,
    secret: bool,
    required: bool,
}

impl BuiltinMcpCatalog {
    /// Reads the shipped files; a test proves that every one of them is valid.
    #[must_use]
    pub fn new() -> Self {
        let read = |text: &&str| toml::from_str::<File>(text).ok().and_then(entry);
        Self { entries: FILES.iter().filter_map(read).collect() }
    }
}

impl Default for BuiltinMcpCatalog {
    fn default() -> Self {
        Self::new()
    }
}

impl McpCatalog for BuiltinMcpCatalog {
    fn entries(&self) -> &[McpCatalogEntry] {
        &self.entries
    }
}

fn entry(file: File) -> Option<McpCatalogEntry> {
    let transport = match (file.command, file.url) {
        (Some(command), None) => McpTransport::Stdio { command, args: file.args, env: file.env },
        (None, Some(url)) => McpTransport::Http { url, headers: file.headers },
        _ => return None,
    };
    let sign_in = match (file.sign_in, file.setup_url) {
        (None, None) => McpCatalogSignIn::None,
        (Some(SignIn::Browser), None) => McpCatalogSignIn::Browser,
        (Some(SignIn::RegisteredApp), Some(setup_url)) => {
            McpCatalogSignIn::RegisteredApp { setup_url }
        }
        _ => return None,
    };
    let inputs = file
        .inputs
        .into_iter()
        .map(|input| McpCatalogInput {
            id: input.id,
            secret: input.secret,
            required: input.required,
        })
        .collect();
    Some(McpCatalogEntry {
        id: file.id,
        name: file.name,
        publisher: file.publisher,
        official: file.official,
        category: file.category,
        icon: file.icon,
        transport,
        inputs,
        sign_in,
    })
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use orch_application::mcp::ports::McpCatalog;
    use orch_domain::{McpServerId, McpTransport, plain_secret_entry};

    use super::{BuiltinMcpCatalog, FILES};

    #[test]
    fn every_shipped_file_is_a_usable_server() {
        let catalog = BuiltinMcpCatalog::new();
        assert_eq!(catalog.entries().len(), FILES.len());
        let ids: HashSet<_> = catalog.entries().iter().map(|entry| &entry.id).collect();
        assert_eq!(ids.len(), FILES.len());
        for entry in catalog.entries() {
            assert!(McpServerId::new(&entry.id).is_ok(), "{}", entry.id);
            if let McpTransport::Http { url, .. } = &entry.transport {
                assert!(url.starts_with("https://"), "{url}");
            }
            for input in &entry.inputs {
                assert!(entry.credential_for(input).is_some(), "{} {}", entry.id, input.id);
            }
            // Nothing is left to fill in, and nothing looks like a credential.
            let filled = entry.filled(|_| Some("vault:global/KEY".to_owned()));
            assert!(!format!("{filled:?}").contains("{{"), "{}", entry.id);
            assert_eq!(plain_secret_entry(&filled), None, "{}", entry.id);
        }
    }
}

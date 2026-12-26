//! Picks the servers an agent run connects to.

use super::mcp_server_config::McpServerConfig;

/// Enabled servers an agent may use, sorted by id. A project server replaces the global one of the
/// same id, even when it is disabled. An empty `allowed` list means every enabled server.
#[must_use]
pub fn select_mcp_servers(
    global: Vec<McpServerConfig>,
    project: Vec<McpServerConfig>,
    allowed: &[String],
) -> Vec<McpServerConfig> {
    let mut servers: Vec<_> = global
        .into_iter()
        .filter(|server| project.iter().all(|own| own.id() != server.id()))
        .collect();
    servers.extend(project);
    servers.retain(|server| {
        server.enabled()
            && (allowed.is_empty() || allowed.iter().any(|id| id == server.id().as_str()))
    });
    servers.sort_by(|a, b| a.id().as_str().cmp(b.id().as_str()));
    servers
}

#[cfg(test)]
mod tests {
    use super::select_mcp_servers;
    use crate::{McpServerConfig, McpServerId, McpServerScope, McpTransport};

    fn server(id: &str, name: &str, enabled: bool) -> McpServerConfig {
        McpServerConfig::new(
            McpServerId::new(id).expect("id"),
            name,
            McpServerScope::Global,
            McpTransport::Http { url: "https://mcp.example".to_owned(), headers: vec![] },
            enabled,
        )
        .expect("server")
    }

    fn names(servers: &[McpServerConfig]) -> Vec<&str> {
        servers.iter().map(McpServerConfig::display_name).collect()
    }

    #[test]
    fn no_choice_means_every_enabled_server() {
        let global = vec![server("jira", "Jira", true), server("off", "Off", false)];
        let selected = select_mcp_servers(global, vec![server("docs", "Docs", true)], &[]);
        assert_eq!(names(&selected), ["Docs", "Jira"]);
    }

    #[test]
    fn a_choice_narrows_the_list_and_never_revives_a_disabled_server() {
        let global = vec![server("jira", "Jira", true), server("off", "Off", false)];
        let allowed = ["jira".to_owned(), "off".to_owned(), "gone".to_owned()];
        assert_eq!(names(&select_mcp_servers(global, vec![], &allowed)), ["Jira"]);
    }

    #[test]
    fn the_project_server_replaces_the_global_one() {
        let global = || vec![server("jira", "Global", true)];
        let own = select_mcp_servers(global(), vec![server("jira", "Own", true)], &[]);
        assert_eq!(names(&own), ["Own"]);
        let off = select_mcp_servers(global(), vec![server("jira", "Own", false)], &[]);
        assert!(off.is_empty());
    }
}

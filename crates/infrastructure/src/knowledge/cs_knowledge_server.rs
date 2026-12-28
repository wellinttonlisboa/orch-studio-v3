//! [`CsKnowledgeServer`].

use std::path::{Path, PathBuf};

use application::knowledge::ports::KnowledgeServer;
use domain::{AgentRunOwner, ConnectedMcpServer, McpServerId, McpTransport, ProjectId};

/// Name that the agents see.
const ID: &str = "code-studio";
const TOOL: &str = "knowledge_search";
/// The folder of the configuration depends on it, and some CLIs hide it from their servers.
const CONFIG_HOME: &str = "XDG_CONFIG_HOME";

/// Inside of the app its name also tells the system, as in `cs-darwin`.
fn is_cs(program: &Path) -> bool {
    let name = program.file_stem().and_then(|own| own.to_str()).unwrap_or_default();
    name == "cs" || name.starts_with("cs-")
}

/// Starts this same program, `cs`, as a server for one agent.
pub struct CsKnowledgeServer {
    program: Option<PathBuf>,
}

impl CsKnowledgeServer {
    /// For the program that is running, when it is `cs`.
    #[must_use]
    pub fn of_this_program() -> Self {
        let own = std::env::current_exe().and_then(std::fs::canonicalize).ok();
        Self { program: own.filter(|own| is_cs(own)) }
    }

    /// For a program in a known place.
    #[must_use]
    pub const fn at(program: PathBuf) -> Self {
        Self { program: Some(program) }
    }
}

impl KnowledgeServer for CsKnowledgeServer {
    fn for_agent(
        &self,
        project_id: &ProjectId,
        owner: &AgentRunOwner,
    ) -> Option<ConnectedMcpServer> {
        let program = self.program.as_ref()?.to_str()?.to_owned();
        let args = ["mcp", "serve", "--project", project_id.as_str(), "--agent", &owner.key()];
        let home = std::env::var(CONFIG_HOME).ok().filter(|own| !own.is_empty());
        Some(ConnectedMcpServer {
            id: McpServerId::new(ID).ok()?,
            transport: McpTransport::Stdio {
                command: program,
                args: args.map(str::to_owned).to_vec(),
                env: home.map(|own| format!("{CONFIG_HOME}={own}")).into_iter().collect(),
            },
            allowed_tools: vec![TOOL.to_owned()],
            refused_tools: Vec::new(),
        })
    }
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use super::is_cs;

    #[test]
    fn the_program_inside_of_the_app_is_the_same() {
        for own in ["/usr/bin/cs", "/App/Resources/sidecar/cs-darwin", "sidecar/cs-win.exe"] {
            assert!(is_cs(Path::new(own)), "{own}");
        }
        assert!(!is_cs(Path::new("/usr/bin/csh")) && !is_cs(Path::new("/x/infrastructure-1f")));
    }
}

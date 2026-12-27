use clap::Subcommand;

use super::mcp_serve::McpServeArgs;

#[derive(Subcommand)]
pub enum McpCommands {
    /// List configured MCP servers.
    List {
        /// Project id for project-scoped servers (omit for global).
        #[arg(long)]
        project: Option<String>,
        #[arg(long)]
        json: bool,
    },
    /// Probe an MCP transport (stdio or HTTP).
    Probe {
        /// `stdio` or `http`.
        #[arg(long)]
        kind: String,
        #[arg(long)]
        command: Option<String>,
        #[arg(long)]
        url: Option<String>,
        #[arg(long, value_delimiter = ',')]
        args: Vec<String>,
        #[arg(long)]
        json: bool,
    },
    /// Run Code Studio as a stdio MCP server for a project.
    Serve(McpServeArgs),
}

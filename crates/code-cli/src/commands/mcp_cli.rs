use clap::Subcommand;

use super::mcp_serve::McpServeArgs;

#[derive(Subcommand)]
pub enum McpCommands {
    List {
        #[arg(long)]
        project: Option<String>,
        #[arg(long)]
        json: bool,
    },
    Probe {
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
    Serve(McpServeArgs),
}

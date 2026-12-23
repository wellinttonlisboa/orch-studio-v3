pub mod agents_cli;
pub mod agents_detect;
pub mod agents_rescan;
pub mod agents_sync_rules;
pub mod analyze_cli;
pub mod board_add_card;
pub mod board_cli;
pub mod board_get;
pub mod board_move_card;
pub mod doctor_cli;
pub mod git_cli;
pub mod git_commit;
pub mod git_status;
pub mod health;
pub mod init_cli;
pub mod knowledge_cli;
pub mod knowledge_commands;
pub mod mcp_cli;
pub mod mcp_commands;
pub mod mcp_serve;
pub mod projects_add;
pub mod projects_cli;
pub mod projects_list;
pub mod projects_remove;
pub mod rag_cli;
pub mod rag_commands;
pub mod serve;
pub mod sprint_cli;
pub mod sprint_commands;

use std::net::SocketAddr;

use clap::{Parser, Subcommand};
use orch_application::system::use_cases::get_system_health::WORKSPACE_VERSION;
use orch_bootstrap::OrchRuntime;

pub use self::agents_cli::AgentsCommands;
pub use self::board_cli::BoardCommands;
pub use self::git_cli::GitCommands;
pub use self::knowledge_cli::KnowledgeCommands;
pub use self::mcp_cli::McpCommands;
pub use self::projects_cli::ProjectsCommands;
pub use self::rag_cli::RagCommands;
pub use self::sprint_cli::SprintCommands;

#[derive(Parser)]
#[command(name = "orch", version = WORKSPACE_VERSION, about = "Orch Studio v3")]
pub struct Cli {
    #[command(subcommand)]
    pub command: Option<Commands>,
}

#[derive(Subcommand)]
pub enum Commands {
    /// Print backend health JSON.
    Health,
    /// Environment and project diagnostics.
    Doctor {
        /// Registered project id for scoped checks.
        #[arg(long)]
        project: Option<String>,
        /// Emit JSON only.
        #[arg(long)]
        json: bool,
    },
    /// Analyze a workspace directory without registering.
    Analyze {
        /// Workspace root path.
        path: String,
        #[arg(long)]
        json: bool,
    },
    /// Initialize Orch files and register the project.
    Init {
        /// Workspace root path.
        path: String,
        #[arg(long)]
        name: Option<String>,
        #[arg(long)]
        git: bool,
        #[arg(long)]
        json: bool,
    },
    /// Agent commands.
    Agents {
        #[command(subcommand)]
        command: AgentsCommands,
    },
    /// Registered projects.
    Projects {
        #[command(subcommand)]
        command: ProjectsCommands,
    },
    /// Kanban board.
    Board {
        #[command(subcommand)]
        command: BoardCommands,
    },
    /// Git operations for a project workspace.
    Git {
        #[command(subcommand)]
        command: GitCommands,
    },
    /// Sprint planning.
    Sprint {
        #[command(subcommand)]
        command: SprintCommands,
    },
    /// Project knowledge (ADR, rules, memories).
    Knowledge {
        #[command(subcommand)]
        command: Box<KnowledgeCommands>,
    },
    /// Retrieval-augmented generation.
    Rag {
        #[command(subcommand)]
        command: RagCommands,
    },
    /// Model Context Protocol servers.
    Mcp {
        #[command(subcommand)]
        command: McpCommands,
    },
    /// Start HTTP API.
    Serve {
        /// Listen address.
        #[arg(long, default_value = "127.0.0.1:9470")]
        bind: SocketAddr,
    },
}

pub async fn runtime() -> OrchRuntime {
    OrchRuntime::bootstrap().await.unwrap_or_else(|err| {
        eprintln!("{err}");
        std::process::exit(1);
    })
}
